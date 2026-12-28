//! `OsFamily`: the family of an operating system, by word. The one owner of the three words `linux`, `windows` and `apple`.
//!
//! Pattern: Value Object - a closed enum whose word is the file and wire form. The formats of paths and shortcuts and the key
//! files of the door take the family from here and carry no set of their own.

use std::fmt;
use std::str::FromStr;

use crate::ValueProblem;

/// The family of an operating system. The set can grow with the platforms we serve, so a caller outside this crate matches
/// with a wildcard arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum OsFamily {
    /// The Linux family (`linux`).
    Linux,
    /// The Windows family (`windows`).
    Windows,
    /// The Apple family (`apple`): macOS, iOS and their siblings.
    Apple,
}

impl OsFamily {
    /// Every family, in the order of the words.
    pub const ALL: &'static [Self] = &[Self::Linux, Self::Windows, Self::Apple];

    /// The family written as `text`: exactly the lower-case word, nothing else (no case fold, no spaces).
    ///
    /// # Errors
    /// `NotInList` for any other text.
    pub fn parse(text: &str) -> Result<Self, ValueProblem> {
        Self::ALL
            .iter()
            .copied()
            .find(|family| family.name() == text)
            .ok_or(ValueProblem::NotInList)
    }

    /// The word of the family.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::Windows => "windows",
            Self::Apple => "apple",
        }
    }
}

impl fmt::Display for OsFamily {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for OsFamily {
    type Err = ValueProblem;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text)
    }
}
