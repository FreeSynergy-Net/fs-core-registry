//! The command: mode, target and sorted parameters.
//!
//! Pattern: Value Object with a Builder - `Command::new` sorts the parameters and holds every bound.

use fs_core_value::{CommandWord, KindName, ModuleName, ObjectId, ProgramName};

use crate::{CommandError, FrontendName, LIMITS, Param, ParamName, WorkflowName};

/// What the command asks for: do it, or show the result.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Mode {
    /// Do the action.
    Act,
    /// Show the object in place.
    Render,
}

/// What the command points at.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Target {
    /// A word of a module: `fs:<module>.<word>`.
    Word {
        /// The module.
        module: ModuleName,
        /// The word.
        word: CommandWord,
    },
    /// An object: `fs:object/<kind>/<id>`.
    Object {
        /// The kind of the object.
        kind: KindName,
        /// Its id.
        id: ObjectId,
    },
    /// A program, optionally in one frontend: `fs:program/<name>[?frontend=<name>]`.
    Program {
        /// The program.
        name: ProgramName,
        /// The frontend to open it in.
        frontend: Option<FrontendName>,
    },
    /// A workflow: `fs:workflow/<name>`.
    Workflow {
        /// The workflow.
        name: WorkflowName,
    },
}

impl Target {
    /// The canonical target text; parameters are not part of it.
    #[must_use]
    pub fn text(&self) -> String {
        match self {
            Self::Word { module, word } => format!("fs:{module}.{word}"),
            Self::Object { kind, id } => format!("fs:object/{kind}/{id}"),
            Self::Program {
                name,
                frontend: None,
            } => format!("fs:program/{name}"),
            Self::Program {
                name,
                frontend: Some(frontend),
            } => format!("fs:program/{name}?frontend={frontend}"),
            Self::Workflow { name } => format!("fs:workflow/{name}"),
        }
    }
}

/// The one command every notation gives.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Command {
    mode: Mode,
    target: Target,
    params: Vec<(ParamName, Param)>,
}

impl Command {
    /// A command; the parameters are sorted by name, so the order given never matters.
    ///
    /// # Errors
    /// `TooManyParams` (over 32), `ParamValueTooLong` (a text value over 1 KiB), `DuplicateParam` (a name twice),
    /// `TargetTooLong` (the target text over 2 KiB), `CommandTooLarge` (the whole canonical command over 64 KiB). A list is
    /// checked when it is built (`ParamList::new`); the whole size is checked here by the same function `encode` uses, so every
    /// command that exists can be encoded.
    pub fn new(
        mode: Mode,
        target: Target,
        mut params: Vec<(ParamName, Param)>,
    ) -> Result<Self, CommandError> {
        if params.len() > LIMITS.params {
            return Err(CommandError::TooManyParams);
        }
        if params
            .iter()
            .any(|(_, value)| matches!(value, Param::Text(text) if text.len() > LIMITS.text_bytes))
        {
            return Err(CommandError::ParamValueTooLong);
        }
        params.sort_by(|a, b| a.0.cmp(&b.0));
        if params.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            return Err(CommandError::DuplicateParam);
        }
        if target.text().len() > LIMITS.target_text_bytes {
            return Err(CommandError::TargetTooLong);
        }
        let command = Self {
            mode,
            target,
            params,
        };
        crate::encode::encoded_size(&command)?;
        Ok(command)
    }

    /// The mode.
    #[must_use]
    pub const fn mode(&self) -> Mode {
        self.mode
    }

    /// The target.
    #[must_use]
    pub const fn target(&self) -> &Target {
        &self.target
    }

    /// The parameters, sorted by name, each name once.
    #[must_use]
    pub fn params(&self) -> &[(ParamName, Param)] {
        &self.params
    }

    /// The canonical target text (`fs:<module>.<word>`, `fs:object/<kind>/<id>`, `fs:program/<name>[?frontend=<name>]`,
    /// `fs:workflow/<name>`) for display; the parameters are not part of it.
    #[must_use]
    pub fn target_text(&self) -> String {
        self.target.text()
    }
}
