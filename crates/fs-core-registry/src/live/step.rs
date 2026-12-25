//! The state machine of a live view: the state and one step per kind of message.
//!
//! Pattern: State. Pure functions over the state: no lock, no clock (the caller hands in `now_ms`), so every rule is a plain row.

use std::sync::Arc;

use super::update::{Position, Revision, Update};
use super::view::{Applied, ViewEvent, ViewEventKind};

pub(crate) enum State<T> {
    /// Nothing seen yet.
    Waiting,
    /// The object as the owner last said it.
    Current {
        value: Arc<T>,
        revision: Revision,
        position: Position,
        heard_ms: u64,
    },
    /// A gap or a bad revision after `after`, the object then at `revision`: nothing is served until a snapshot that is not older.
    Behind { after: Position, revision: Revision },
    /// The owner deleted the object at `position`.
    Gone { position: Position },
}

/// One step of the state machine.
pub(crate) fn step<T>(
    state: &mut State<T>,
    update: Update<T>,
    now_ms: u64,
) -> (Applied, Option<ViewEvent>) {
    match update {
        Update::Snapshot {
            position,
            revision,
            value,
        } => snapshot(state, position, revision, value, now_ms),
        Update::Change {
            position,
            revision,
            value,
        } => change(state, position, revision, value, now_ms),
        Update::Gone { position } => gone(state, position),
    }
}

/// A whole object: it resets a view that is behind, but a snapshot older than what the view holds never becomes current, in no
/// state: an earlier position, or a lower revision than the one held (a replayed snapshot would serve a revoked grant again). After a
/// gap that is the position and the revision the view had when it fell behind.
fn snapshot<T>(
    state: &mut State<T>,
    position: Position,
    revision: Revision,
    value: T,
    now_ms: u64,
) -> (Applied, Option<ViewEvent>) {
    let older = match state {
        State::Current {
            position: at,
            revision: held,
            ..
        }
        | State::Behind {
            after: at,
            revision: held,
        } => position < *at || revision < *held,
        State::Gone { position: at } => position <= *at,
        State::Waiting => false,
    };
    if older {
        return (Applied::Ignored, None);
    }
    *state = State::Current {
        value: Arc::new(value),
        revision,
        position,
        heard_ms: now_ms,
    };
    (
        Applied::Accepted,
        Some(event(ViewEventKind::Changed, position)),
    )
}

/// The next change: exactly the next position with a higher revision; an old one is ignored; anything else puts the view behind.
fn change<T>(
    state: &mut State<T>,
    position: Position,
    revision: Revision,
    value: T,
    now_ms: u64,
) -> (Applied, Option<ViewEvent>) {
    let State::Current {
        revision: held,
        position: at,
        ..
    } = state
    else {
        return (Applied::NeedSnapshot, None);
    };
    if position <= *at {
        return (Applied::Ignored, None);
    }
    if position == at.next() && revision > *held {
        *state = State::Current {
            value: Arc::new(value),
            revision,
            position,
            heard_ms: now_ms,
        };
        return (
            Applied::Accepted,
            Some(event(ViewEventKind::Changed, position)),
        );
    }
    fall_behind(state)
}

/// The owner deleted the object: exactly the next position ends the view; a gap puts it behind.
fn gone<T>(state: &mut State<T>, position: Position) -> (Applied, Option<ViewEvent>) {
    match state {
        State::Current { position: at, .. } => {
            if position <= *at {
                return (Applied::Ignored, None);
            }
            if position == at.next() {
                *state = State::Gone { position };
                return (
                    Applied::Accepted,
                    Some(event(ViewEventKind::Gone, position)),
                );
            }
            fall_behind(state)
        }
        State::Gone { .. } => (Applied::Ignored, None),
        State::Waiting | State::Behind { .. } => (Applied::NeedSnapshot, None),
    }
}

/// The view cannot follow: it keeps the position and the revision it had and refuses reads until a snapshot that is not older.
fn fall_behind<T>(state: &mut State<T>) -> (Applied, Option<ViewEvent>) {
    let State::Current {
        position, revision, ..
    } = state
    else {
        return (Applied::NeedSnapshot, None);
    };
    let (after, held) = (*position, *revision);
    *state = State::Behind {
        after,
        revision: held,
    };
    (
        Applied::NeedSnapshot,
        Some(event(ViewEventKind::Behind, after)),
    )
}

fn event(kind: ViewEventKind, position: Position) -> ViewEvent {
    ViewEvent { kind, position }
}
