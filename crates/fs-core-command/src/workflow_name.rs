//! The name of a workflow.
//!
//! Pattern: Value Object - the KEY of a workflow (`object.create.direct`), not the title a person reads.

use std::fmt;

use crate::CommandError;
use fs_core_value::check_kebab;

/// The most segments a workflow name has.
pub const WORKFLOW_SEGMENTS_MAX: usize = 8;
/// The most bytes a workflow name has, dots included.
pub const WORKFLOW_NAME_MAX: usize = 128;

/// The name of a workflow: one to [`WORKFLOW_SEGMENTS_MAX`] kebab segments joined by single dots (`object.create.direct`,
/// `encounter.fight-small-big.show`), at most [`WORKFLOW_NAME_MAX`] bytes. The shipped flows decide the shape: object, verb and
/// manner are three segments. Each segment keeps the rule of the other names (lower-case letters, digits and `-`, the first a
/// letter, the last a letter or digit, no `--`); an empty segment, a leading or a trailing dot is refused.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WorkflowName(String);

impl WorkflowName {
    /// The name `text`, kept as written.
    ///
    /// # Errors
    /// [`CommandError::BadName`] when a segment is not a kebab word, there are none or too many, or the text is too long.
    pub fn parse(text: &str) -> Result<Self, CommandError> {
        let segments = text.split('.').count();
        if text.len() > WORKFLOW_NAME_MAX || segments > WORKFLOW_SEGMENTS_MAX {
            return Err(CommandError::BadName);
        }
        text.split('.')
            .try_for_each(|segment| check_kebab(segment).map_err(|_| CommandError::BadName))?;
        Ok(Self(text.to_owned()))
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for WorkflowName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
