//! The checked names of the core, in one place.
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]) - text checked once, then read as written. Four names are
//! here: [`KindName`] (the kind of an object), [`CommandWord`] and [`ModuleName`] (kebab words) and [`ProgramName`] (the short
//! name of a program); the kebab rule
//! is one function, [`check_kebab`].

mod checked;
mod command_word;
mod kebab;
mod kind;
mod module_name;
mod program_name;

pub use checked::CheckedName;
pub use command_word::{COMMAND_WORD_MAX, CommandWord};
pub use kebab::{KEBAB_WORD_MAX, check_kebab};
pub use kind::{KIND_NAME_MAX, KindName};
pub use module_name::{MODULE_NAME_MAX, ModuleName};
pub use program_name::{PROGRAM_NAME_MAX, ProgramName};
