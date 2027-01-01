//! The language of a text: the shape of a BCP 47 tag (`de`, `pt-BR`, `zh-Hant-TW`), checked once at the edge.
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]) - checked once, then read as written. Only the SHAPE is checked: a
//! first subtag of 2 to 8 ASCII letters, then subtags of 1 to 8 ASCII letters or digits, all joined by one `-`, at most
//! [`LANGUAGE_MAX`] bytes. The full grammar of RFC 5646, the case the RFC recommends and the registry of IANA are read by the format
//! package `fs-object-language-tag`; the case is kept, so `pt-BR` and `pt-br` are two values: whoever uses a tag as a KEY canonicalises it through that package first. A tag that starts with the private-use singleton (`x-...`) is refused (its first subtag is one letter). This name only says "text shaped like a language tag", so a component can hold one without that package.

use super::CheckedName;
use crate::ValueProblem;

/// The longest language tag, in bytes (the limit RFC 5646 recommends for a tag).
pub const LANGUAGE_MAX: usize = 35;

/// The longest subtag, in bytes.
const SUBTAG_MAX: usize = 8;

/// Pattern: Value Object - a language tag shaped as BCP 47: 2 to [`LANGUAGE_MAX`] bytes, subtags joined by `-`, the first 2 to 8 ASCII
/// letters, every later one 1 to 8 ASCII letters or digits; the case is kept as written. No `Default`: there is no empty language.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Language {
    tag: String,
}

impl Language {
    /// English (`en`): the fallback a component shows when no language is chosen.
    #[must_use]
    pub fn english() -> Self {
        Self {
            tag: "en".to_owned(),
        }
    }

    /// The first subtag (the primary language: `pt` of `pt-BR`), as written.
    #[must_use]
    pub fn primary(&self) -> &str {
        self.tag.split('-').next().unwrap_or(&self.tag)
    }
}

impl CheckedName for Language {
    fn parse(text: &str) -> Result<Self, ValueProblem> {
        if text.is_empty() {
            return Err(ValueProblem::Empty);
        }
        if text.len() > LANGUAGE_MAX {
            return Err(ValueProblem::TooLong);
        }
        let mut parts = text.split('-');
        let first = parts.next().unwrap_or_default();
        let head = (2..=SUBTAG_MAX).contains(&first.len())
            && first.bytes().all(|b| b.is_ascii_alphabetic());
        let rest = parts.all(|p| {
            (1..=SUBTAG_MAX).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric())
        });
        if !(head && rest) {
            return Err(ValueProblem::Character);
        }
        Ok(Self {
            tag: text.to_owned(),
        })
    }

    fn as_str(&self) -> &str {
        &self.tag
    }
}

impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.tag)
    }
}
