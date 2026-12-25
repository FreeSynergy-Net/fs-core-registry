//! `BasicValue`: what every basic type does - check, normalise, suggest.
//!
//! Pattern: Template method over a Value object - one trait, each type fills in `parse` and `canonical`; `check` and the
//! default `suggest` come with the trait. A program or a form depends on this trait, never on a concrete type.

use crate::{BasicType, ValueProblem};

/// A value of one basic type, valid by construction.
pub trait BasicValue: Sized {
    /// The kind this value belongs to.
    const KIND: BasicType;

    /// Check and normalise what was typed (spaces around it do not matter).
    ///
    /// # Errors
    /// The first rule the text breaks.
    fn parse(typed: &str) -> Result<Self, ValueProblem>;

    /// The canonical text to store and compare (equal values have equal canonical text).
    fn canonical(&self) -> String;

    /// Whether `typed` is a value, without keeping it; what a field asks on every key.
    ///
    /// # Errors
    /// The same as [`BasicValue::parse`].
    fn check(typed: &str) -> Result<(), ValueProblem> {
        Self::parse(typed).map(|_| ())
    }

    /// Completions of what is typed, from `known` values of the same type (best first).
    ///
    /// The default offers nothing: a type with no sensible completion says so by leaving this out (it does not invent one).
    /// `known` holds canonical texts.
    #[must_use]
    fn suggest(typed: &str, known: &[&str]) -> Vec<String> {
        let _ = (typed, known);
        Vec::new()
    }
}
