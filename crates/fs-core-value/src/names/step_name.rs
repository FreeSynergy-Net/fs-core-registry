//! The id of a step of a workflow, as a context reference names it.
//!
//! Pattern: Value Object - a kebab word checked once, then read as written. It is the same rule as the step id of a workflow object, so a step id the sheet accepts always parses in a reference and the reverse.

use super::{CheckedName, KEBAB_WORD_MAX, check_kebab};
use crate::ValueProblem;

/// The longest step name, in bytes.
pub const STEP_NAME_MAX: usize = KEBAB_WORD_MAX;

/// The id of a step (`prepare`): a kebab word of 1 to 63 bytes (lower-case ASCII letters, digits, `-`; the first a letter, the last a letter or
/// digit, no `--`). It never holds a dot, so a dotted reference text is never ambiguous. No `Default`: there is no empty name.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StepName(String);

impl CheckedName for StepName {
    fn parse(text: &str) -> Result<Self, ValueProblem> {
        check_kebab(text)?;
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for StepName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
