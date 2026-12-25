//! The revision, the entry log and the write rule of the registry: rows RL-1 to RL-6.
//!
//! Pattern: Conformance rows.

use fs_core_registry::{Action, Actor, Keyed, Refused, Registry, WriteRule};

struct Item(&'static str);

impl Keyed for Item {
    fn key(&self) -> &str {
        self.0
    }
}

fn open_list() -> Registry<Item> {
    Registry::new().with_rule(WriteRule::only(["module-host"]))
}

/// RL-1: every change raises the list revision; a variant knows the revision at which it was added.
#[test]
fn rl1_the_revision_counts_changes() {
    let mut r = open_list();
    assert_eq!(r.revision(), 0);
    r.register(Box::new(Item("a"))).unwrap();
    r.register_as("module-host", Box::new(Item("b")), 10)
        .unwrap();
    assert_eq!(r.revision(), 2);
    assert_eq!(r.view("a").map(|(i, rev)| (i.key(), rev)), Some(("a", 1)));
    assert_eq!(r.view("b").map(|(_, rev)| rev), Some(2));
    r.remove_as("module-host", "a", 11).unwrap();
    assert_eq!(r.revision(), 3);
    assert!(r.view("a").is_none());
}

/// RL-2: the log says who registered or removed what and when; the composition root has no clock and says so.
#[test]
fn rl2_the_log_names_actor_and_time() {
    let mut r = open_list();
    r.register(Box::new(Item("a"))).unwrap();
    r.register_as("module-host", Box::new(Item("b")), 10)
        .unwrap();
    r.remove_as("module-host", "b", 20).unwrap();
    let lines: Vec<_> = r
        .log()
        .map(|l| {
            (
                l.revision,
                l.action,
                l.key.clone(),
                l.actor.clone(),
                l.at_ms,
            )
        })
        .collect();
    assert_eq!(
        lines,
        [
            (1, Action::Registered, "a".into(), Actor::Root, None),
            (
                2,
                Action::Registered,
                "b".into(),
                Actor::Named("module-host".into()),
                Some(10)
            ),
            (
                3,
                Action::Removed,
                "b".into(),
                Actor::Named("module-host".into()),
                Some(20)
            ),
        ]
    );
}

/// RL-3: who may write is data of the list: an actor the rule does not name is refused for both words, nothing changes and nothing is logged.
#[test]
fn rl3_the_write_rule_refuses_an_actor_it_does_not_name() {
    let mut r = open_list();
    r.register(Box::new(Item("a"))).unwrap();
    let refused = r
        .register_as("a-module", Box::new(Item("x")), 1)
        .unwrap_err();
    assert_eq!(refused, Refused::NotAllowed("a-module".into()));
    assert_eq!(refused.code(), "registry-write-not-allowed");
    assert_eq!(
        r.remove_as("a-module", "a", 2)
            .map(|_| ())
            .unwrap_err()
            .code(),
        "registry-write-not-allowed"
    );
    assert_eq!((r.len(), r.revision(), r.log().count()), (1, 1, 1));
}

/// RL-4: a list with no rule lets nobody write at runtime (the default); the composition root still fills it.
#[test]
fn rl4_the_default_rule_is_nobody() {
    let mut r = Registry::<Item>::new();
    assert!(r.register_as("anyone", Box::new(Item("a")), 1).is_err());
    assert!(r.register(Box::new(Item("a"))).is_ok());
    assert_eq!(r.rule().actors().count(), 0);
}

/// RL-5: a taken key, an empty key and an unknown key are refused as before and change nothing: no revision, no log line.
#[test]
fn rl5_refusals_change_nothing() {
    let mut r = open_list();
    r.register_as("module-host", Box::new(Item("a")), 1)
        .unwrap();
    assert_eq!(
        r.register_as("module-host", Box::new(Item("a")), 2)
            .unwrap_err(),
        Refused::Taken("a".into())
    );
    assert_eq!(
        r.register_as("module-host", Box::new(Item("")), 2)
            .unwrap_err(),
        Refused::EmptyKey
    );
    assert_eq!(
        r.remove_as("module-host", "zz", 2).map(|_| ()).unwrap_err(),
        Refused::Unknown("zz".into())
    );
    assert_eq!((r.revision(), r.log().count()), (1, 1));
}

/// RL-6: the log is bounded: when it is full the oldest lines go and ONE counter says how many, so a reader sees that lines are missing.
#[test]
fn rl6_a_full_log_drops_the_oldest_and_counts() {
    let mut r = open_list().with_log_bound(2);
    for (i, key) in ["a", "b", "c", "d"].into_iter().enumerate() {
        r.register_as("module-host", Box::new(Item(key)), i as u64)
            .unwrap();
    }
    assert_eq!(
        r.log().map(|l| l.key.as_str()).collect::<Vec<_>>(),
        ["c", "d"]
    );
    assert_eq!(r.log_dropped(), 2);
    assert_eq!(r.revision(), 4, "the revision is not the log");
}
