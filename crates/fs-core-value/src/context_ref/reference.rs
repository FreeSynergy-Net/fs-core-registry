//! `ContextRef`: a typed pointer into the context of a workflow run.
//!
//! Pattern: Value Object - a closed set of three (the subject, a named input, a field of an earlier step), checked once in
//! the constructors and in [`ContextRef::parse`], then read as written. It only POINTS: no index, no expression, no default.
//! Resolving it is the job of the run that holds the context, never of this crate.

use super::{CONTEXT_REF_LIMITS, ContextRefBytesError, FieldPath, bytes};
use crate::{CheckedName, InputName, StepName, ValueProblem};

const ROOT_SUBJECT: &str = "subject";
const ROOT_INPUT: &str = "input";
const ROOT_STEP: &str = "step";

/// A reference into the context of a run. Three roots, never a fourth without a decision:
/// `.subject` (the object the workflow was started for; it has no field path), `.input.<name>` (a named input) and
/// `.step.<step>.<field>` (a field of the answer of an earlier step). The text form is the only spelling: lower case, no
/// whitespace, at most [`CONTEXT_REF_LIMITS`]`.text_bytes` bytes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ContextRef {
    /// The subject of the run: it resolves to the object id of the subject as its canonical text. It has no field path; a field
    /// of the subject is read by a step of its own and then used as `.step.<step>.<field>`.
    Subject,
    /// A named input of the run.
    Input(InputName),
    /// A field of the answer of an earlier step.
    Step {
        /// The step whose answer is read.
        step: StepName,
        /// Where in that answer the value stands.
        field: FieldPath,
    },
}

impl ContextRef {
    /// A reference to a field of a step.
    ///
    /// # Errors
    /// `TooLong` when the canonical text would be longer than the limit.
    pub fn step(step: StepName, field: FieldPath) -> Result<Self, ValueProblem> {
        let reference = Self::Step { step, field };
        if reference.text().len() > CONTEXT_REF_LIMITS.text_bytes {
            return Err(ValueProblem::TooLong);
        }
        Ok(reference)
    }

    /// The reference written as `text`: `.subject`, `.input.<name>` or `.step.<step>.<seg>[.<seg>...]`, canonical form only.
    ///
    /// # Errors
    /// `Empty` for no text or a missing name or segment; `TooLong` over the text limit or a name limit; `UnknownRoot`
    /// when the text does not start with a dot and a root word; `TooManySegments` for `.subject.<anything>`, extra
    /// parts after an input name, or too many field segments; `Character` for anything a kebab word refuses.
    pub fn parse(text: &str) -> Result<Self, ValueProblem> {
        if text.is_empty() {
            return Err(ValueProblem::Empty);
        }
        if text.len() > CONTEXT_REF_LIMITS.text_bytes {
            return Err(ValueProblem::TooLong);
        }
        let body = text.strip_prefix('.').ok_or(ValueProblem::UnknownRoot)?;
        let mut parts = body.split('.');
        let root = parts.next().unwrap_or_default();
        match root {
            ROOT_SUBJECT => match parts.next() {
                None => Ok(Self::Subject),
                Some(_) => Err(ValueProblem::TooManySegments),
            },
            ROOT_INPUT => {
                let name = InputName::parse(parts.next().ok_or(ValueProblem::Empty)?)?;
                match parts.next() {
                    None => Ok(Self::Input(name)),
                    Some(_) => Err(ValueProblem::TooManySegments),
                }
            }
            ROOT_STEP => {
                let step = StepName::parse(parts.next().ok_or(ValueProblem::Empty)?)?;
                Self::step(step, FieldPath::from_segments(parts)?)
            }
            _ => Err(ValueProblem::UnknownRoot),
        }
    }

    /// The canonical text; `parse(r.text())` is `r`.
    #[must_use]
    pub fn text(&self) -> String {
        match self {
            Self::Subject => format!(".{ROOT_SUBJECT}"),
            Self::Input(name) => format!(".{ROOT_INPUT}.{name}"),
            Self::Step { step, field } => format!(".{ROOT_STEP}.{step}.{field}"),
        }
    }

    /// The canonical bytes: a kind byte (0 subject, 1 input, 2 step), the name field, and for a step a count byte and the
    /// segment fields; each field is four length bytes (big-endian) and the bytes.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        bytes::encode(self)
    }

    /// The reference of canonical `bytes`, read strictly.
    ///
    /// # Errors
    /// [`ContextRefBytesError`]: an unknown kind, a count of 0 or over the limit, trailing bytes, text that is not
    /// UTF-8, or a field that breaks the rule of its name.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ContextRefBytesError> {
        bytes::decode(bytes)
    }
}

impl std::fmt::Display for ContextRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text())
    }
}

impl std::str::FromStr for ContextRef {
    type Err = ValueProblem;

    fn from_str(text: &str) -> Result<Self, ValueProblem> {
        Self::parse(text)
    }
}
