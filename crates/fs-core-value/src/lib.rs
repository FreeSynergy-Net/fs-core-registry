//! `fs-core-value`: the pure values of the core, checked once at the edge and read as written afterwards.
//!
//! * Names: [`CheckedName`], [`KindName`], [`CommandWord`], [`ModuleName`], [`ProfileName`], [`ObjectName`], [`ProgramName`] and the one kebab rule [`check_kebab`].
//! * Context reference: [`ContextRef`] (`.subject`, `.input.<name>`, `.step.<step>.<field>`) with [`InputName`], [`StepName`], [`FieldPath`]
//!   and the one table of limits [`CONTEXT_REF_LIMITS`].
//! * Outcome: [`Outcome`] (`yes`, `yes:<object id>`, `no:<reason>`, `nothing`, `not-yet:<pending>`) with [`Reason`], [`Pending`] and the one
//!   table of limits [`OUTCOME_LIMITS`].
//! * Identity: [`ObjectId`] (UUID version 7), [`Reference`] (the absolute IRI that is the id of an object), [`Revision`],
//!   [`MediaType`], [`FileRef`].
//! * People and origin: [`PartyKind`], [`PersonRef`], [`ChangeOrigin`].
//! * Activity words: [`ActivityKind`], the closed list of the `ActivityStreams` 2.0 activity types of the command catalog.
//! * Kinds of value: [`BasicType`] with the trait [`BasicValue`], and the names [`ValueKindName`] and [`StandardName`]
//!   with [`Count`], [`Written`] and [`Canonical`].
//! * Measures: [`Amount`] (an exact bounded decimal), [`UnitRef`] (a UN/ECE Rec 20 unit code, shape only) and [`Quantity`] (both).
//! * Refusals: [`ValueProblem`], a stable code per reason (`ErrorCode` of `fs-core-code`).
//!
//! No wire form, no clock, no storage. The optional feature `serde` (off by default) adds hand-written `Serialize` and
//! `Deserialize` of the checked values: each reads through its own parser and refuses what the parser refuses. Layer 1: depends on `fs-core-code`, and on two foreign crates only where a
//! value cannot work without one (see `Cargo.toml`).
//!
//! Pattern: Value object.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod activity;
mod amount;
mod basic_type;
mod basic_value;
mod change_origin;
mod context_ref;
mod count;
mod digest;
mod file_ref;
mod kind_key;
mod line;
mod media_type;
mod names;
mod object_id;
mod os_family;
mod outcome;
mod party;
mod problem;
mod prose;
mod quantity;
mod reference;
mod revision;
#[cfg(feature = "serde")]
mod serde_impls;
mod standard_name;
mod text_line;
mod unit_ref;
mod value_kind_name;
mod version;
mod written;

pub use activity::ActivityKind;
pub use amount::{AMOUNT_DIGITS_MAX, AMOUNT_SCALE_MAX, Amount};
pub use basic_type::BasicType;
pub use basic_value::BasicValue;
pub use change_origin::ChangeOrigin;
pub use context_ref::{
    CONTEXT_REF_LIMITS, ContextRef, ContextRefBytesError, ContextRefLimits, FieldPath,
};
pub use count::Count;
pub use digest::{DIGEST_LEN, Digest};
pub use file_ref::FileRef;
pub use kind_key::{KIND_KEY_MAX, KindKey};
pub use line::{LINE_MAX_CHARS, Line};
pub use media_type::MediaType;
pub use names::{
    COMMAND_WORD_MAX, CheckedName, CommandWord, INPUT_NAME_MAX, InputName, KEBAB_WORD_MAX,
    KIND_NAME_MAX, KindName, MODULE_NAME_MAX, ModuleName, OBJECT_NAME_MAX,
    OBJECT_NAME_SEGMENTS_MAX, ObjectName, PACKAGE_NAME_MAX, PROFILE_NAME_MAX, PROGRAM_NAME_MAX,
    PROVIDER_NAME_MAX, PackageName, ProfileName, ProgramName, ProviderName, STEP_NAME_MAX,
    StepName, check_kebab,
};
pub use object_id::ObjectId;
pub use os_family::OsFamily;
pub use outcome::{OUTCOME_LIMITS, Outcome, OutcomeBytesError, OutcomeLimits, Pending, Reason};
pub use party::{PARTY_KIND_WORDS, PartyKind, PersonRef};
pub use problem::ValueProblem;
pub use prose::{PROSE_MAX_CHARS, Prose};
pub use quantity::Quantity;
pub use reference::{Reference, URI_MAX};
pub use revision::Revision;
pub use standard_name::{STANDARD_NAME_MAX, StandardName};
pub use unit_ref::{UNIT_REF_MAX, UNIT_REF_MIN, UnitRef};
pub use value_kind_name::{VALUE_KIND_NAME_MAX, ValueKindName};
pub use version::{PreReleaseId, VERSION_MAX, Version};
pub use written::{Canonical, Written};
