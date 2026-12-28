//! The generic output of an answer: a basic type and its text.
//!
//! Pattern: Value Object - closed, plain data. `fs_core_value::BasicValue` is a trait, so the answer carries what every
//! basic value has on the wire: its [`BasicType`] and its canonical text. The text is read as written; the part that asked
//! checks it at its own edge with the `parse` of its own value type.

use fs_core_value::{BasicType, BasicValue, Canonical, Written};

use super::AnswerError;
use crate::CommandError;

/// The longest text of an output, in bytes.
pub const MAX_OUTPUT_TEXT: usize = 1024;

/// One output value: the kind and the text, unchecked beyond its bounds.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct AnswerValue {
    kind: BasicType,
    text: Written,
}

impl AnswerValue {
    /// The output of `kind` with `text`.
    ///
    /// # Errors
    /// [`AnswerError::UnknownTag`] for `BasicType::Unknown`; [`AnswerError::Read`] with `FieldTooLong` for a text over
    /// [`MAX_OUTPUT_TEXT`] bytes.
    pub fn new(kind: BasicType, text: &str) -> Result<Self, AnswerError> {
        if kind == BasicType::Unknown {
            return Err(AnswerError::UnknownTag);
        }
        if text.len() > MAX_OUTPUT_TEXT {
            return Err(AnswerError::Read(CommandError::FieldTooLong));
        }
        Ok(Self {
            kind,
            text: Written::new(text),
        })
    }

    /// The output that is the checked value `value`, as its canonical text.
    ///
    /// # Errors
    /// As for [`new`](Self::new).
    pub fn of<V: BasicValue>(value: &V) -> Result<Self, AnswerError> {
        Self::new(V::KIND, Canonical::of(value).as_str())
    }

    /// The kind of the value.
    #[must_use]
    pub fn kind(&self) -> BasicType {
        self.kind
    }

    /// The text, as it came in.
    #[must_use]
    pub fn text(&self) -> &str {
        self.text.as_str()
    }
}

/// An output can be a person's text (a name, an address): a log or a test failure shows its kind and its length, never the text.
impl std::fmt::Debug for AnswerValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AnswerValue")
            .field("kind", &self.kind)
            .field("len", &self.text.as_str().len())
            .finish_non_exhaustive()
    }
}
