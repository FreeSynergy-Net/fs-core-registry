//! The checked names of the core, in one place.
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]) - text checked once, then read as written. Six names are
//! here: [`KindName`] (the kind of an object), [`CommandWord`], [`ModuleName`] and [`ProfileName`] (kebab words),
//! [`ProgramName`] (the short name of a program) and [`ObjectName`] (the dotted name of a shared object); the kebab rule
//! is one function, [`check_kebab`].

mod checked;
mod command_word;
mod kebab;
mod kind;
mod module_name;
mod object_name;
mod profile_name;
mod program_name;

pub use checked::CheckedName;
pub use command_word::{COMMAND_WORD_MAX, CommandWord};
pub use kebab::{KEBAB_WORD_MAX, check_kebab};
pub use kind::{KIND_NAME_MAX, KindName};
pub use module_name::{MODULE_NAME_MAX, ModuleName};
pub use object_name::{OBJECT_NAME_MAX, OBJECT_NAME_SEGMENTS_MAX, ObjectName};
pub use profile_name::{PROFILE_NAME_MAX, ProfileName};
pub use program_name::{PROGRAM_NAME_MAX, ProgramName};
