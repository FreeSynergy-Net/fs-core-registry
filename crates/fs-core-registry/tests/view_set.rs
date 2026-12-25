//! A set of live views, one per key: rows VS-1 to VS-3.
//!
//! Pattern: Conformance rows.

use fs_core_registry::live::{
    Applied, Owner, OwnerTaken, Position, Refusal, Revision, Update, ViewSet,
};

fn snap(position: u64, text: &str) -> Update<String> {
    Update::Snapshot {
        position: Position(position),
        revision: Revision(1),
        value: text.to_owned(),
    }
}

/// VS-1: a gap in one view never marks the others behind; only the key that fell behind asks for a snapshot.
#[test]
fn vs1_a_gap_in_one_view_leaves_the_others_alone() {
    let set = ViewSet::<&str, String>::new(None);
    let (groups, grants) = (Owner::new("groups"), Owner::new("grants"));
    set.add("groups", groups.clone()).unwrap();
    set.add("grants", grants.clone()).unwrap();
    set.apply(&"groups", &groups, snap(1, "g"), 0);
    set.apply(&"grants", &grants, snap(1, "r"), 0);
    let gap = Update::Change {
        position: Position(5),
        revision: Revision(2),
        value: "x".into(),
    };
    assert_eq!(set.apply(&"groups", &groups, gap, 1), Applied::NeedSnapshot);
    assert_eq!(set.read(&"groups", 1).unwrap_err().code(), "view-behind");
    assert_eq!(*set.read(&"grants", 1).unwrap().value, "r");
    assert_eq!(set.needing_snapshot(), ["groups"]);
}

/// VS-2: the owner of a key is fixed when it is added: the same owner gets the same view, another owner is refused, and a message of
/// another sender changes nothing.
#[test]
fn vs2_a_key_has_one_owner() {
    let set = ViewSet::<&str, String>::new(None);
    let (a, b) = (Owner::new("a"), Owner::new("b"));
    let first = set.add("k", a.clone()).unwrap();
    assert!(std::sync::Arc::ptr_eq(
        &first,
        &set.add("k", a.clone()).unwrap()
    ));
    assert_eq!(set.add("k", b.clone()).err(), Some(OwnerTaken));
    assert_eq!(set.apply(&"k", &b, snap(1, "evil"), 0), Applied::NotOwner);
    assert_eq!(first.read(0).unwrap_err(), Refusal::NotYetSeen);
}

/// VS-3: a key nobody added has no owner: reads are not-yet-seen and a message changes nothing.
#[test]
fn vs3_an_unknown_key_is_not_seen() {
    let set = ViewSet::<&str, String>::new(None);
    assert_eq!(set.read(&"none", 0).unwrap_err(), Refusal::NotYetSeen);
    assert_eq!(
        set.apply(&"none", &Owner::new("a"), snap(1, "x"), 0),
        Applied::NotOwner
    );
    assert_eq!(set.needing_snapshot(), Vec::<&str>::new());
}
