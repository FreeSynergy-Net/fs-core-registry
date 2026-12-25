//! ONE registry type for every category of variants.
//!
//! Pattern: Registry (`coding.md` section 2) - key -> object behind one trait; a new variant is one object plus one `register` call, no
//! existing file changes. Deviation: filled explicitly by the composition root (no `inventory`/`linkme`: link-time collection does
//! not work for a module that is loaded later or runs in another process); a later-loaded variant registers a proxy object the same way.

use std::collections::BTreeMap;
use std::fmt;

use crate::log::{Action, Actor, DEFAULT_LOG_BOUND, EntryLog, LogEntry};
use crate::rule::WriteRule;

/// Pattern: Registry (entry side) - every variant names itself; the key is its only identity in the registry.
/// Spelling: lower case, digits and `.`, `-`, `_` (`person.update`, `all`, `linux-gnu`); a version as `name@x.y.z` where one is needed.
pub trait Keyed {
    /// The key of this variant. The same on every call.
    fn key(&self) -> &str;
}

/// Why a variant was not registered. Nothing changed in the registry.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refused {
    /// The key is taken: a second variant under the same key is refused, never replaced silently (no shadowing).
    Taken(String),
    /// The variant has an empty key.
    EmptyKey,
    /// The write rule of the list does not let this actor write; nothing changed.
    NotAllowed(String),
    /// There is no variant under this key (a removal); nothing changed.
    Unknown(String),
}

impl Refused {
    /// The code for stderr and messages.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Taken(_) => "registry-key-taken",
            Self::EmptyKey => "registry-key-empty",
            Self::NotAllowed(_) => "registry-write-not-allowed",
            Self::Unknown(_) => "registry-key-unknown",
        }
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Taken(key) | Self::Unknown(key) => write!(f, "{}: {key}", self.code()),
            Self::NotAllowed(actor) => write!(f, "{}: {actor}", self.code()),
            Self::EmptyKey => f.write_str(self.code()),
        }
    }
}

impl std::error::Error for Refused {}

/// Pattern: Registry - key -> variant object, in key order. `T` is the trait of the category (`dyn Handler<S>`, `dyn Renderer` ...).
pub struct Registry<T: ?Sized> {
    entries: BTreeMap<String, Box<T>>,
    /// The list revision at which each variant was added.
    added: BTreeMap<String, u64>,
    /// The list revision: raised by every change; a reader that holds a revision knows whether the list moved.
    revision: u64,
    log: EntryLog,
    rule: WriteRule,
}

impl<T: ?Sized + Keyed> Registry<T> {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
            added: BTreeMap::new(),
            revision: 0,
            log: EntryLog::new(DEFAULT_LOG_BOUND),
            rule: WriteRule::nobody(),
        }
    }

    /// The same list with a write rule: who may register and remove at runtime (`register_as`, `remove_as`). The rule is data the owner of
    /// the list hands in.
    #[must_use]
    pub fn with_rule(mut self, rule: WriteRule) -> Self {
        self.rule = rule;
        self
    }

    /// The same list with an entry log of at most `bound` lines (at least 1); older lines go and are counted.
    #[must_use]
    pub fn with_log_bound(mut self, bound: usize) -> Self {
        self.log.set_bound(bound);
        self
    }

    /// The write rule of this list.
    #[must_use]
    pub fn rule(&self) -> &WriteRule {
        &self.rule
    }

    /// The list revision: 0 for a new list, raised by every registration and removal.
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// The variant under `key` with the list revision at which it was added (a reader that keeps the revision knows when it changed).
    #[must_use]
    pub fn view(&self, key: &str) -> Option<(&T, u64)> {
        let entry = self.entries.get(key)?;
        Some((&**entry, self.added.get(key).copied().unwrap_or(0)))
    }

    /// The log lines, oldest first.
    pub fn log(&self) -> impl Iterator<Item = &LogEntry> {
        self.log.entries()
    }

    /// How many log lines were dropped because the log was full.
    #[must_use]
    pub fn log_dropped(&self) -> u64 {
        self.log.dropped()
    }

    /// [`Registry::register`] for a runtime writer: the write rule must allow `actor`; the change is logged with `actor` and `at_ms`.
    ///
    /// # Errors
    /// [`Refused`]: the actor may not write, the key is empty or in use; nothing changed (a refusal is not logged: it changed nothing).
    pub fn register_as(
        &mut self,
        actor: &str,
        entry: Box<T>,
        at_ms: u64,
    ) -> Result<String, Refused> {
        if !self.rule.allows(actor) {
            return Err(Refused::NotAllowed(actor.to_owned()));
        }
        self.add(entry, Actor::Named(actor.to_owned()), Some(at_ms))
    }

    /// Takes the variant under `key` away; the write rule must allow `actor`.
    ///
    /// # Errors
    /// [`Refused`]: the actor may not write, or there is no such key; nothing changed.
    pub fn remove_as(&mut self, actor: &str, key: &str, at_ms: u64) -> Result<Box<T>, Refused> {
        if !self.rule.allows(actor) {
            return Err(Refused::NotAllowed(actor.to_owned()));
        }
        let entry = self
            .entries
            .remove(key)
            .ok_or_else(|| Refused::Unknown(key.to_owned()))?;
        self.added.remove(key);
        self.revision += 1;
        self.log.push(LogEntry {
            revision: self.revision,
            action: Action::Removed,
            key: key.to_owned(),
            actor: Actor::Named(actor.to_owned()),
            at_ms: Some(at_ms),
        });
        Ok(entry)
    }

    fn add(&mut self, entry: Box<T>, actor: Actor, at_ms: Option<u64>) -> Result<String, Refused> {
        let key = entry.key().to_owned();
        if key.is_empty() {
            return Err(Refused::EmptyKey);
        }
        if self.entries.contains_key(&key) {
            return Err(Refused::Taken(key));
        }
        self.revision += 1;
        self.entries.insert(key.clone(), entry);
        self.added.insert(key.clone(), self.revision);
        self.log.push(LogEntry {
            revision: self.revision,
            action: Action::Registered,
            key: key.clone(),
            actor,
            at_ms,
        });
        Ok(key)
    }

    /// Add a variant under its own key.
    ///
    /// # Errors
    /// [`Refused`]: the key is empty or in use; nothing changed.
    pub fn register(&mut self, entry: Box<T>) -> Result<&mut Self, Refused> {
        self.insert(entry)?;
        Ok(self)
    }

    /// [`Registry::register`], answering the key the variant is stored under. The key is read ONCE: a caller that keeps its
    /// own index beside the registry uses this answer and never asks the variant again.
    ///
    /// # Errors
    /// [`Refused`]: the key is empty or in use; nothing changed.
    pub fn insert(&mut self, entry: Box<T>) -> Result<String, Refused> {
        self.add(entry, Actor::Root, None)
    }

    /// The variant under `key`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&T> {
        self.entries.get(key).map(|b| &**b)
    }

    /// All variants in key order.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.entries.values().map(|b| &**b)
    }

    /// All keys in order.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(String::as_str)
    }

    /// How many variants.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether there is none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl<T: ?Sized + Keyed> Default for Registry<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: ?Sized> fmt::Debug for Registry<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.entries.keys()).finish()
    }
}
