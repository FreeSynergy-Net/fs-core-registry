//! The name of a module as a provider.
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]) - checked once, then read as written. It says which module
//! provides something and who holds a link; it names a module, never a person and never a kind.

use super::CheckedName;
use crate::ValueProblem;

/// The longest name of a provider, in bytes.
pub const PROVIDER_NAME_MAX: usize = 128;

/// The provider key of a module (`net.example.catalog`): 1 to [`PROVIDER_NAME_MAX`] bytes of ASCII letters, digits, `-`, `_`,
/// `.`, the first a letter. Case counts. No `Default`: there is no empty provider.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProviderName(String);

impl CheckedName for ProviderName {
    fn parse(text: &str) -> Result<Self, ValueProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(ValueProblem::Empty);
        };
        if text.len() > PROVIDER_NAME_MAX {
            return Err(ValueProblem::TooLong);
        }
        let inside = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.');
        if !first.is_ascii_alphabetic() || !text.bytes().all(inside) {
            return Err(ValueProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ProviderName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
