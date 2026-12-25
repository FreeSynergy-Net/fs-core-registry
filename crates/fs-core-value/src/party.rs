//! `PartyKind` and `PersonRef`: how a human is named in data.
//!
//! Pattern: Value Object - a person is always a reference to the person, never a free name.

use crate::{ObjectId, Reference};

/// The kind of what a person reference points at, AS2 names. A cache: when it differs from the target, the target counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PartyKind {
    /// A profile of a person.
    Profile,
    /// A person.
    Person,
    /// A group.
    Group,
    /// An organisation.
    Organization,
}

/// The words of [`PartyKind`] in the order of the enum.
pub const PARTY_KIND_WORDS: &[&str] = &["profile", "person", "group", "organization"];

impl PartyKind {
    /// The word of this kind, one of [`PARTY_KIND_WORDS`].
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Profile => PARTY_KIND_WORDS[0],
            Self::Person => PARTY_KIND_WORDS[1],
            Self::Group => PARTY_KIND_WORDS[2],
            Self::Organization => PARTY_KIND_WORDS[3],
        }
    }

    /// The kind of a word, the reverse of [`Self::word`]. `None` for every other word: the reader refuses it and never
    /// takes another kind in its place.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        [Self::Profile, Self::Person, Self::Group, Self::Organization]
            .into_iter()
            .find(|kind| kind.word() == word)
    }
}

/// A reference to a person. `frozen_copy` only for issued documents (a booking), otherwise `None`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PersonRef {
    /// The IRI of the person (a [`Reference`]: `urn:uuid:...` locally, `https://...` for a foreign actor).
    pub id: Reference,
    /// What the target is.
    pub kind: PartyKind,
    /// The frozen copy of the person's data at issue time, where a document demands one.
    pub frozen_copy: Option<ObjectId>,
}
