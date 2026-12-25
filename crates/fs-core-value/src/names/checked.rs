//! [`CheckedName`]: what every checked name of the contract is.
//!
//! Pattern: Layer Supertype - one base for every checked name that refuses with a `ValueProblem`.

use crate::ValueProblem;

/// What every checked name is: parsed once, then read as written.
pub trait CheckedName: Sized + Clone + Eq + std::hash::Hash + Ord + std::fmt::Display {
    /// The name `text`, kept exactly as written (no trimming, no change of case).
    ///
    /// # Errors
    /// `Empty`, `TooLong`, `Character`: `text` does not have the form of this name.
    fn parse(text: &str) -> Result<Self, ValueProblem>;

    /// The name as text, for the outer edge only (wire, file, database column, message).
    fn as_str(&self) -> &str;
}
