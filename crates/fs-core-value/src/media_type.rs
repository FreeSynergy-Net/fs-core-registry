//! `MediaType`: an IANA media type, the one of the family.
//!
//! Pattern: Value Object - checked on construction (RFC 6838 section 4.2), folded to lower case, parameters left out, so
//! two spellings of one type are one value.

use crate::ValueProblem;

/// The longest type or subtype, in characters (RFC 6838 section 4.2).
const PART_MAX: usize = 127;

/// A media type `type/subtype`, folded to lower case, without parameters.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MediaType(String);

impl MediaType {
    /// Reads `type/subtype`; upper case is folded, anything after a `;` (parameters) is left out.
    ///
    /// # Errors
    /// `Empty` for nothing; `BadMediaType` when one of the two names is missing, longer than 127 characters or has a
    /// character RFC 6838 section 4.2 does not allow (a letter or digit first, then letters, digits and
    /// `! # $ & - ^ _ . +`).
    pub fn parse(text: &str) -> Result<Self, ValueProblem> {
        let bare = text.split(';').next().unwrap_or("").trim();
        if bare.is_empty() {
            return Err(ValueProblem::Empty);
        }
        let bare = bare.to_ascii_lowercase();
        match bare.split_once('/') {
            Some((kind, subtype)) if restricted(kind) && restricted(subtype) => Ok(Self(bare)),
            _ => Err(ValueProblem::BadMediaType),
        }
    }

    /// The whole name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The part before the `/` (`text`).
    #[must_use]
    pub fn kind(&self) -> &str {
        self.0.split_once('/').map_or("", |(kind, _)| kind)
    }

    /// The part after the `/` (`markdown`).
    #[must_use]
    pub fn subtype(&self) -> &str {
        self.0.split_once('/').map_or("", |(_, subtype)| subtype)
    }
}

impl std::fmt::Display for MediaType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// One `restricted-name` of RFC 6838 section 4.2.
fn restricted(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && name.len() <= PART_MAX
        && chars.all(|c| c.is_ascii_alphanumeric() || "!#$&-^_.+".contains(c))
}
impl crate::BasicValue for MediaType {
    const KIND: crate::BasicType = crate::BasicType::MediaType;

    fn parse(typed: &str) -> Result<Self, ValueProblem> {
        Self::parse(typed)
    }

    fn canonical(&self) -> String {
        self.0.clone()
    }
}
