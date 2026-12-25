//! The live view: one row per rule of `src/live.rs`.
//!
//! Pattern: Conformance rows (one test per rule).

use fs_core_registry::live::{
    Applied, LiveView, Owner, Position, Refusal, Revision, Update, ViewEventKind,
};

fn owner() -> Owner {
    Owner::new("fs-core-texts")
}

fn snapshot(position: u64, revision: u64, text: &str) -> Update<String> {
    Update::Snapshot {
        position: Position(position),
        revision: Revision(revision),
        value: text.to_owned(),
    }
}

fn change(position: u64, revision: u64, text: &str) -> Update<String> {
    Update::Change {
        position: Position(position),
        revision: Revision(revision),
        value: text.to_owned(),
    }
}

fn view() -> LiveView<String> {
    LiveView::new(owner(), None)
}

/// LV-1: nothing is read before the owner told something; the host should ask for a snapshot.
#[test]
fn lv1_nothing_seen_is_refused_and_asks_for_a_snapshot() {
    let v = view();
    assert_eq!(v.read(0).unwrap_err(), Refusal::NotYetSeen);
    assert!(v.needs_snapshot());
}

/// LV-2: a snapshot, then the next change: the view shows the owner's object (the same shared value, never a copy that drifts).
#[test]
fn lv2_the_view_follows_the_owner() {
    let v = view();
    assert_eq!(
        v.apply(&owner(), snapshot(10, 1, "en"), 0),
        Applied::Accepted
    );
    let first = v.read(0).unwrap();
    assert_eq!(*first.value, "en");
    assert_eq!(v.apply(&owner(), change(11, 2, "de"), 1), Applied::Accepted);
    let second = v.read(1).unwrap();
    assert_eq!(
        (&*second.value, second.revision, second.position),
        (&"de".to_owned(), Revision(2), Position(11))
    );
    assert_eq!(*first.value, "en", "a read taken earlier stays what it was");
    assert!(!v.needs_snapshot());
}

/// LV-3: only the owner feeds the view; another sender changes nothing.
#[test]
fn lv3_a_message_of_another_sender_changes_nothing() {
    let v = view();
    v.apply(&owner(), snapshot(1, 1, "en"), 0);
    let other = Owner::new("a-module");
    assert_eq!(v.apply(&other, change(2, 2, "evil"), 1), Applied::NotOwner);
    assert_eq!(
        v.apply(&other, snapshot(9, 9, "evil"), 1),
        Applied::NotOwner
    );
    assert_eq!(*v.read(1).unwrap().value, "en");
}

/// LV-4: an old or repeated change is ignored and changes nothing.
#[test]
fn lv4_old_and_repeated_changes_are_ignored() {
    let v = view();
    v.apply(&owner(), snapshot(5, 3, "a"), 0);
    v.apply(&owner(), change(6, 4, "b"), 1);
    assert_eq!(v.apply(&owner(), change(6, 4, "b"), 2), Applied::Ignored);
    assert_eq!(v.apply(&owner(), change(5, 3, "a"), 2), Applied::Ignored);
    assert_eq!(
        v.apply(&owner(), snapshot(4, 1, "older"), 2),
        Applied::Ignored
    );
    assert_eq!(*v.read(2).unwrap().value, "b");
}

/// LV-5: a gap puts the view behind: reads are refused (not stale data), the host is told to ask; a snapshot brings it back.
#[test]
fn lv5_a_gap_refuses_reads_until_a_snapshot() {
    let v = view();
    v.apply(&owner(), snapshot(1, 1, "a"), 0);
    assert_eq!(
        v.apply(&owner(), change(3, 2, "c"), 1),
        Applied::NeedSnapshot
    );
    assert_eq!(v.read(1).unwrap_err(), Refusal::Behind(Position(1)));
    assert_eq!(Refusal::Behind(Position(1)).code(), "view-behind");
    assert!(v.needs_snapshot());
    // a change while behind does not help
    assert_eq!(
        v.apply(&owner(), change(2, 2, "b"), 2),
        Applied::NeedSnapshot
    );
    assert!(v.read(2).is_err());
    assert_eq!(v.apply(&owner(), snapshot(3, 2, "c"), 3), Applied::Accepted);
    assert_eq!(*v.read(3).unwrap().value, "c");
}

/// LV-6: a revision that does not grow with the next position is the owner's fault: the view is behind, never silently wrong.
#[test]
fn lv6_a_revision_that_does_not_grow_puts_the_view_behind() {
    let v = view();
    v.apply(&owner(), snapshot(1, 5, "a"), 0);
    assert_eq!(
        v.apply(&owner(), change(2, 5, "b"), 1),
        Applied::NeedSnapshot
    );
    assert_eq!(v.read(1).unwrap_err().code(), "view-behind");
}

/// LV-7: a change before any snapshot cannot be followed; the view stays waiting.
#[test]
fn lv7_a_change_before_a_snapshot_asks_for_one() {
    let v = view();
    assert_eq!(
        v.apply(&owner(), change(1, 1, "a"), 0),
        Applied::NeedSnapshot
    );
    assert_eq!(v.read(0).unwrap_err(), Refusal::NotYetSeen);
}

/// LV-8: an owner that is silent for longer than the bound makes reads refused; a heartbeat (only from the owner) brings them back.
#[test]
fn lv8_silence_refuses_reads() {
    let v = LiveView::new(owner(), Some(1_000));
    v.apply(&owner(), snapshot(1, 1, "a"), 0);
    assert!(v.read(1_000).is_ok());
    assert_eq!(v.read(1_001).unwrap_err(), Refusal::Silent);
    assert_eq!(Refusal::Silent.code(), "view-silent");
    v.heard(&Owner::new("a-module"), 1_001);
    assert!(
        v.read(1_001).is_err(),
        "another sender's heartbeat does not count"
    );
    v.heard(&owner(), 1_001);
    assert!(v.read(1_002).is_ok());
}

/// LV-9: the owner deleting the object ends the view until a newer snapshot; an older snapshot does not bring it back.
#[test]
fn lv9_gone_until_a_newer_snapshot() {
    let v = view();
    v.apply(&owner(), snapshot(1, 1, "a"), 0);
    assert_eq!(
        v.apply(
            &owner(),
            Update::Gone {
                position: Position(2)
            },
            1
        ),
        Applied::Accepted
    );
    assert_eq!(v.read(1).unwrap_err(), Refusal::Gone);
    assert_eq!(v.apply(&owner(), snapshot(1, 1, "a"), 2), Applied::Ignored);
    assert!(v.read(2).is_err());
    assert_eq!(
        v.apply(&owner(), snapshot(3, 1, "again"), 3),
        Applied::Accepted
    );
    assert_eq!(*v.read(3).unwrap().value, "again");
}

/// LV-10: subscribers hear a change, falling behind and deletion once each; a subscriber that is gone is dropped without harm.
#[test]
fn lv10_subscribers_hear_each_change_once() {
    let v = view();
    let heard = v.subscribe();
    drop(v.subscribe());
    v.apply(&owner(), snapshot(1, 1, "a"), 0);
    v.apply(&owner(), change(2, 2, "b"), 1);
    v.apply(&owner(), change(2, 2, "b"), 1); // repeated: no event
    v.apply(&owner(), change(9, 3, "x"), 2); // gap
    let events: Vec<_> = heard.try_iter().map(|e| e.kind).collect();
    assert_eq!(
        events,
        [
            ViewEventKind::Changed,
            ViewEventKind::Changed,
            ViewEventKind::Behind
        ]
    );
    v.apply(&owner(), snapshot(10, 4, "y"), 3);
    v.apply(
        &owner(),
        Update::Gone {
            position: Position(11),
        },
        4,
    );
    let after: Vec<_> = heard.try_iter().map(|e| e.kind).collect();
    assert_eq!(after, [ViewEventKind::Changed, ViewEventKind::Gone]);
}

/// LV-11: a view that is behind after position p does NOT take a snapshot older than p (a replayed snapshot would serve a revoked
/// grant again); reads stay refused. A snapshot at p or later brings it back.
#[test]
fn lv11_a_behind_view_ignores_an_older_snapshot() {
    let v = view();
    v.apply(&owner(), snapshot(5, 5, "now"), 0);
    assert_eq!(
        v.apply(&owner(), change(9, 6, "gap"), 1),
        Applied::NeedSnapshot
    );
    assert_eq!(
        v.apply(&owner(), snapshot(4, 5, "replayed"), 2),
        Applied::Ignored
    );
    assert_eq!(v.read(2).unwrap_err(), Refusal::Behind(Position(5)));
    assert_eq!(
        v.apply(&owner(), snapshot(9, 6, "fresh"), 3),
        Applied::Accepted
    );
    assert_eq!(*v.read(3).unwrap().value, "fresh");
}

/// LV-12: a snapshot with a LOWER revision is ignored in every state, also at the same position or a later one.
#[test]
fn lv12_a_snapshot_with_a_lower_revision_is_ignored() {
    let v = view();
    v.apply(&owner(), snapshot(5, 5, "now"), 0);
    assert_eq!(
        v.apply(&owner(), snapshot(5, 4, "lower"), 1),
        Applied::Ignored
    );
    assert_eq!(
        v.apply(&owner(), snapshot(8, 3, "lower later"), 1),
        Applied::Ignored
    );
    assert_eq!(*v.read(1).unwrap().value, "now");
    // behind: the revision held when the view fell behind is the floor
    v.apply(&owner(), change(9, 6, "gap"), 2);
    assert_eq!(
        v.apply(&owner(), snapshot(10, 4, "lower"), 3),
        Applied::Ignored
    );
    assert!(v.read(3).is_err());
}
