//! The live view of an owner's object.
//!
//! Pattern: State (waiting, current, behind, gone) + Observer (subscribers get one event per change). The rules, each a row in
//! `tests/live_view.rs`:
//! 1. Only the owner's verified identity feeds the view; a message from any other sender changes nothing.
//! 2. A change is accepted only as the exact next position with a higher revision; an old or repeated one is ignored.
//! 3. A gap, or a revision that does not grow, puts the view BEHIND: reads are refused (never stale data served as current) until
//!    a snapshot arrives that is not older (position at or after the last applied one, revision not lower than the one held); `needs_snapshot` tells the host to ask the owner for one.
//! 4. A view that heard nothing from the owner for longer than its bound refuses reads as silent (the bound is data of the host).
//! 5. The owner deleting the object ends the view: reads are refused as gone until a newer snapshot.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};

use super::step::{State, step};
use super::update::{Owner, Position, Revision, Update};

struct Inner<T> {
    state: State<T>,
    subscribers: Vec<Sender<ViewEvent>>,
}

/// What a subscriber hears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewEventKind {
    /// The object changed (or a snapshot replaced it): read again.
    Changed,
    /// The view fell behind: reads are refused until a snapshot.
    Behind,
    /// The owner deleted the object.
    Gone,
}

/// One event for the subscribers of a view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViewEvent {
    /// What happened.
    pub kind: ViewEventKind,
    /// The position it happened at (for `Behind`: the last position that was applied).
    pub position: Position,
}

/// What a read gives: the object as the owner said it, with where in the owner's sequence it is.
#[derive(Debug)]
pub struct Seen<T> {
    /// The object (shared; never a private copy that could drift).
    pub value: Arc<T>,
    /// Its revision.
    pub revision: Revision,
    /// Its position.
    pub position: Position,
}

/// Why a read is refused. Each refusal has one stable code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The owner has told nothing yet.
    NotYetSeen,
    /// The view fell behind after this position; a snapshot is needed.
    Behind(Position),
    /// The owner was silent for longer than the bound.
    Silent,
    /// The owner deleted the object.
    Gone,
}

impl Refusal {
    /// The stable code of the refusal.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotYetSeen => "view-waiting",
            Self::Behind(_) => "view-behind",
            Self::Silent => "view-silent",
            Self::Gone => "view-gone",
        }
    }
}

/// What `apply` did with one message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Applied {
    /// The view took it.
    Accepted,
    /// An old or repeated message: nothing changed.
    Ignored,
    /// The sender is not the owner: nothing changed; the host logs it.
    NotOwner,
    /// The view cannot follow without a snapshot: the host asks the owner for one.
    NeedSnapshot,
}

/// A view of the object of ONE owner.
pub struct LiveView<T> {
    owner: Owner,
    max_silence_ms: Option<u64>,
    inner: Mutex<Inner<T>>,
}

impl<T> LiveView<T> {
    /// A view of the object of `owner`; `max_silence_ms` is how long the owner may be silent before reads are refused (none: never).
    #[must_use]
    pub fn new(owner: Owner, max_silence_ms: Option<u64>) -> Self {
        Self {
            owner,
            max_silence_ms,
            inner: Mutex::new(Inner {
                state: State::Waiting,
                subscribers: Vec::new(),
            }),
        }
    }

    /// The one sender this view listens to.
    #[must_use]
    pub fn owner(&self) -> &Owner {
        &self.owner
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner<T>> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes one message of `from` (the sender the door client verified) at `now_ms` (monotonic milliseconds the caller read).
    pub fn apply(&self, from: &Owner, update: Update<T>, now_ms: u64) -> Applied {
        if *from != self.owner {
            return Applied::NotOwner;
        }
        let mut inner = self.lock();
        let (applied, event) = step(&mut inner.state, update, now_ms);
        if let Some(event) = event {
            inner.subscribers.retain(|s| s.send(event).is_ok());
        }
        applied
    }

    /// The owner is alive (a heartbeat or any verified message that changes nothing): the silence clock restarts.
    pub fn heard(&self, from: &Owner, now_ms: u64) {
        if *from != self.owner {
            return;
        }
        if let State::Current { heard_ms, .. } = &mut self.lock().state {
            *heard_ms = now_ms;
        }
    }

    /// The object as the owner last said it, or why not.
    ///
    /// # Errors
    /// [`Refusal`]: nothing seen yet, behind, silent, or gone.
    pub fn read(&self, now_ms: u64) -> Result<Seen<T>, Refusal> {
        match &self.lock().state {
            State::Waiting => Err(Refusal::NotYetSeen),
            State::Behind { after, .. } => Err(Refusal::Behind(*after)),
            State::Gone { .. } => Err(Refusal::Gone),
            State::Current {
                value,
                revision,
                position,
                heard_ms,
            } => {
                if let Some(bound) = self.max_silence_ms
                    && now_ms.saturating_sub(*heard_ms) > bound
                {
                    return Err(Refusal::Silent);
                }
                Ok(Seen {
                    value: Arc::clone(value),
                    revision: *revision,
                    position: *position,
                })
            }
        }
    }

    /// True while the view has no usable object and the owner should be asked for a snapshot (waiting, or behind).
    #[must_use]
    pub fn needs_snapshot(&self) -> bool {
        matches!(self.lock().state, State::Waiting | State::Behind { .. })
    }

    /// Hears every change of the view from now on.
    #[must_use]
    pub fn subscribe(&self) -> Receiver<ViewEvent> {
        let (tx, rx) = channel();
        self.lock().subscribers.push(tx);
        rx
    }
}
