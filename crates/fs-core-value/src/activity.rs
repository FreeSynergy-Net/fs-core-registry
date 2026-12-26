//! `ActivityKind`: the closed list of the activity words of the command catalog (`ActivityStreams` 2.0 activity types).
//!
//! Pattern: Value object - a closed list of words of a standard; the word itself is the wire and database form.
//!
//! The list is the words of a STANDARD (`ActivityStreams` 2.0), not a registry of data, so the crate does not grow by
//! it as a collection (the rule of the one-page core: the crate grows only by the rule). It changes only when the
//! standard words that catalogs use change: a new word is a deliberate additive edit with a conformance row. A word
//! that is not in the list is refused with [`ValueProblem::NotInList`] at read time, never read as another word, and a
//! runner compares a value, not text. The word is spelled as in the vocabulary, so case counts: `view` is refused.

use std::fmt;
use std::str::FromStr;

use crate::ValueProblem;

/// An `ActivityStreams` 2.0 activity type. The word ([`ActivityKind::as_str`]) is spelled exactly as in the vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ActivityKind {
    /// Object created.
    Create,
    /// Object updated.
    Update,
    /// Object deleted.
    Delete,
    /// AS2 `Add`.
    Add,
    /// AS2 `Remove`.
    Remove,
    /// AS2 `Offer`.
    Offer,
    /// AS2 `Accept`.
    Accept,
    /// AS2 `Reject`.
    Reject,
    /// Revert of another activity.
    Undo,
    /// AS2 `Read`.
    Read,
    /// AS2 `Invite` (subtype of `Offer`).
    Invite,
    /// AS2 `TentativeAccept` (subtype of `Accept`).
    TentativeAccept,
    /// AS2 `Join`.
    Join,
    /// AS2 `Leave`.
    Leave,
    /// AS2 `Like`.
    Like,
    /// AS2 `Move`.
    Move,
    /// AS2 `View`: something was looked at, nothing changed.
    View,
}

impl ActivityKind {
    /// Every word of the list, in the order of the enum, for a table that has to name them all.
    pub const ALL: &'static [Self] = &[
        Self::Create,
        Self::Update,
        Self::Delete,
        Self::Add,
        Self::Remove,
        Self::Offer,
        Self::Accept,
        Self::Reject,
        Self::Undo,
        Self::Read,
        Self::Invite,
        Self::TentativeAccept,
        Self::Join,
        Self::Leave,
        Self::Like,
        Self::Move,
        Self::View,
    ];

    /// The word (wire and database form), spelled as in the vocabulary.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Create => "Create",
            Self::Update => "Update",
            Self::Delete => "Delete",
            Self::Add => "Add",
            Self::Remove => "Remove",
            Self::Offer => "Offer",
            Self::Accept => "Accept",
            Self::Reject => "Reject",
            Self::Undo => "Undo",
            Self::Read => "Read",
            Self::Invite => "Invite",
            Self::TentativeAccept => "TentativeAccept",
            Self::Join => "Join",
            Self::Leave => "Leave",
            Self::Like => "Like",
            Self::Move => "Move",
            Self::View => "View",
        }
    }

    /// The kind of a word.
    ///
    /// # Errors
    /// [`ValueProblem::NotInList`] for every other text (a typo, a lower-case word, an empty text): it is never read as
    /// another kind.
    pub fn parse(word: &str) -> Result<Self, ValueProblem> {
        Self::ALL
            .iter()
            .copied()
            .find(|kind| kind.as_str() == word)
            .ok_or(ValueProblem::NotInList)
    }
}

impl fmt::Display for ActivityKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ActivityKind {
    type Err = ValueProblem;

    fn from_str(word: &str) -> Result<Self, ValueProblem> {
        Self::parse(word)
    }
}
