//! The checked names of the core, in one place.
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]) - text checked once, then read as written. Eight names are
//! here: [`KindName`] (the kind of an object), [`CommandWord`], [`ModuleName`] and [`ProfileName`] (kebab words),
//! [`ProgramName`] (the short name of a program) and [`ObjectName`] (the dotted name of a shared object), and [`InputName`] and [`StepName`] (the kebab names a context reference holds); the kebab rule
//! is one function, [`check_kebab`].

mod checked;
mod command_word;
mod input_name;
mod kebab;
mod kind;
mod language;
mod module_name;
mod object_name;
mod package_name;
mod profile_name;
mod program_kind_id;
mod program_name;
mod provider_name;
mod step_name;

pub use checked::CheckedName;
pub use command_word::{COMMAND_WORD_MAX, CommandWord};
pub use input_name::{INPUT_NAME_MAX, InputName};
pub use kebab::{KEBAB_WORD_MAX, check_kebab};
pub use kind::{KIND_NAME_MAX, KindName};
pub use language::{LANGUAGE_MAX, Language};
pub use module_name::{MODULE_NAME_MAX, ModuleName};
pub use object_name::{OBJECT_NAME_MAX, OBJECT_NAME_SEGMENTS_MAX, ObjectName};
pub use package_name::{PACKAGE_NAME_MAX, PackageName};
pub use profile_name::{PROFILE_NAME_MAX, ProfileName};
pub use program_kind_id::{PROGRAM_KIND_ID_MAX, ProgramKindId};
pub use program_name::{PROGRAM_NAME_MAX, ProgramName};
pub use provider_name::{PROVIDER_NAME_MAX, ProviderName};
pub use step_name::{STEP_NAME_MAX, StepName};
