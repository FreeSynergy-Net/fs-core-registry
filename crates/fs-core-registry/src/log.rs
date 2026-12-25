//! The entry log of a registry: who registered or removed what, and when.
//!
//! Pattern: Journal (append only, bounded). When the log is full the oldest entries go and ONE counter says how many: a registry never
//! blocks on its log, and a reader sees that entries are missing instead of a log that looks complete.

use std::collections::VecDeque;

/// How many entries a log keeps unless the owner says otherwise (data of the list: `Registry::with_log_bound`).
pub const DEFAULT_LOG_BOUND: usize = 1024;

/// What happened to an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// A variant was added under its key.
    Registered,
    /// A variant was taken away.
    Removed,
}

/// Who did it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Actor {
    /// The composition root filling the list at start (`register`): trusted code, no identity to name.
    Root,
    /// A caller the owner of the list named (the identity its door client verified, never a name the caller wrote itself).
    Named(String),
}

/// One line of the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogEntry {
    /// The list revision this change produced.
    pub revision: u64,
    /// What happened.
    pub action: Action,
    /// The key of the variant.
    pub key: String,
    /// Who did it.
    pub actor: Actor,
    /// When, in monotonic milliseconds the caller read (`None` for the composition root, which has no clock).
    pub at_ms: Option<u64>,
}

/// The bounded journal.
#[derive(Clone, Debug)]
pub(crate) struct EntryLog {
    bound: usize,
    lines: VecDeque<LogEntry>,
    dropped: u64,
}

impl EntryLog {
    pub(crate) fn new(bound: usize) -> Self {
        Self {
            bound: bound.max(1),
            lines: VecDeque::new(),
            dropped: 0,
        }
    }

    pub(crate) fn set_bound(&mut self, bound: usize) {
        self.bound = bound.max(1);
        self.trim();
    }

    pub(crate) fn push(&mut self, entry: LogEntry) {
        self.lines.push_back(entry);
        self.trim();
    }

    fn trim(&mut self) {
        while self.lines.len() > self.bound {
            self.lines.pop_front();
            self.dropped += 1;
        }
    }

    pub(crate) fn entries(&self) -> impl Iterator<Item = &LogEntry> {
        self.lines.iter()
    }

    pub(crate) fn dropped(&self) -> u64 {
        self.dropped
    }
}
