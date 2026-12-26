//! The field path of a context reference: where inside the answer of a step the value stands.
//!
//! Pattern: Value Object - 1 to 4 kebab segments checked once, written joined with dots.

use super::CONTEXT_REF_LIMITS;
use crate::{ValueProblem, check_kebab};

/// The path of a field inside the answer of a step: 1 to [`CONTEXT_REF_LIMITS`]`.field_segments` kebab words (`title`,
/// `author-name`, `head.sha`). No index, no wildcard: the answer of a step is shallow, a deeper answer is a record of its own.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FieldPath(Vec<String>);

impl FieldPath {
    /// The path of the dotted `text` (`head.sha`).
    ///
    /// # Errors
    /// `Empty`, `TooLong` or `Character` when a segment is not a kebab word (an empty segment is `Empty`);
    /// `TooManySegments` when there are more segments than the limit.
    pub fn parse(text: &str) -> Result<Self, ValueProblem> {
        Self::from_segments(text.split('.'))
    }

    /// The path of the given segments, each checked as a kebab word.
    ///
    /// # Errors
    /// As [`parse`](Self::parse); no segment at all is `Empty`.
    pub fn from_segments<'a>(
        segments: impl IntoIterator<Item = &'a str>,
    ) -> Result<Self, ValueProblem> {
        let mut checked = Vec::new();
        for segment in segments {
            if checked.len() == CONTEXT_REF_LIMITS.field_segments {
                return Err(ValueProblem::TooManySegments);
            }
            check_kebab(segment)?;
            checked.push(segment.to_owned());
        }
        if checked.is_empty() {
            return Err(ValueProblem::Empty);
        }
        Ok(Self(checked))
    }

    /// The segments, in order.
    pub fn segments(&self) -> impl ExactSizeIterator<Item = &str> {
        self.0.iter().map(String::as_str)
    }
}

impl std::fmt::Display for FieldPath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0.join("."))
    }
}
