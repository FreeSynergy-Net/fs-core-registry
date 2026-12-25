//! Who may write to a list: DATA of the list, not code.
//!
//! Pattern: Value object (a closed set of actor names the owner of the list hands in; the list never decides by a name written in code).

use std::collections::BTreeSet;

/// The write rule of one list. A list made with `Registry::new` is open for its composition root only (`register`); a runtime writer goes
/// through `register_as` / `remove_as`, which ask this rule.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WriteRule {
    /// The actors that may write. Empty = nobody (the default: a list says who may write, it never guesses).
    actors: BTreeSet<String>,
}

impl WriteRule {
    /// A rule that lets nobody write at runtime (the default).
    #[must_use]
    pub fn nobody() -> Self {
        Self::default()
    }

    /// A rule that lets exactly these actors write.
    #[must_use]
    pub fn only<I, S>(actors: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            actors: actors.into_iter().map(Into::into).collect(),
        }
    }

    /// Whether `actor` may write.
    #[must_use]
    pub fn allows(&self, actor: &str) -> bool {
        self.actors.contains(actor)
    }

    /// The actors that may write, in order (for the list's own description).
    pub fn actors(&self) -> impl Iterator<Item = &str> {
        self.actors.iter().map(String::as_str)
    }
}
