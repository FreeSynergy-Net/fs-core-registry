//! `Revision`: the number of the state of an object.
//!
//! Pattern: Value Object - a counter that starts at 1 and rises by one with every written change. The field is private:
//! a revision is made by [`Revision::first`], [`Revision::next`] or read back with [`Revision::from_number`].

use crate::ValueProblem;

/// The revision of an object (1 for the first state).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision(u64);

impl Revision {
    /// The first revision.
    #[must_use]
    pub const fn first() -> Self {
        Self(1)
    }

    /// The revision after this one; at the highest number it stays there (it never wraps to 0).
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }

    /// A revision read back from storage or the wire; 0 is no revision.
    #[must_use]
    pub const fn from_number(number: u64) -> Option<Self> {
        if number > 0 { Some(Self(number)) } else { None }
    }

    /// The number, for the wire.
    #[must_use]
    pub const fn number(self) -> u64 {
        self.0
    }
}

impl TryFrom<u64> for Revision {
    type Error = ValueProblem;

    fn try_from(number: u64) -> Result<Self, ValueProblem> {
        Self::from_number(number).ok_or(ValueProblem::OutOfRange)
    }
}

impl From<Revision> for u64 {
    fn from(revision: Revision) -> Self {
        revision.0
    }
}
