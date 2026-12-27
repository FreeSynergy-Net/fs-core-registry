//! The two names of the start of a workflow by a command, on the parameter name: one place, so no reader builds or strips a prefix by hand.
//!
//! Pattern: Value Object - typed words on [`ParamName`]; the spellings stay private to this file.

use fs_core_value::check_kebab;

use crate::{CommandError, ParamName};

/// The prefix of a parameter that is an input of the workflow: the parameter `input-title` is the input `title`.
const INPUT_PREFIX: &str = "input-";

/// The parameter that names the subject of the workflow (the object it acts on).
const SUBJECT: &str = "subject";

impl ParamName {
    /// The parameter that names the subject of a workflow.
    #[must_use]
    pub fn subject() -> Self {
        Self(SUBJECT.to_owned())
    }

    /// The parameter of the input `name` of a workflow (`input-<name>`).
    ///
    /// # Errors
    /// [`CommandError::BadName`] when `name` is not a kebab word, or the whole is not a parameter name.
    pub fn input(name: &str) -> Result<Self, CommandError> {
        check_kebab(name).map_err(|_| CommandError::BadName)?;
        Self::parse(&format!("{INPUT_PREFIX}{name}"))
    }

    /// Whether this is the subject parameter.
    #[must_use]
    pub fn is_subject(&self) -> bool {
        self.0 == SUBJECT
    }

    /// The name of the input this parameter carries (`input-title` gives `title`), or `None` when it is not an input parameter.
    #[must_use]
    pub fn input_name(&self) -> Option<&str> {
        self.0
            .strip_prefix(INPUT_PREFIX)
            .filter(|rest| !rest.is_empty())
    }
}
