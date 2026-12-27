//! `fs-core-command`: the one command as a pure value, and its canonical bytes `fs-command/2`.
//!
//! Every notation (command line, markdown link, html element, program file) gives the same [`Command`]: a [`Mode`], a
//! [`Target`] and a list of named parameters (a text or a list of texts), sorted by name. The bytes defined here are the one form the notations
//! are compared by; a notation never adds meaning to them.
//!
//! * [`Command`], [`Mode`], [`Target`] - the command; `Command::new` is the only way in and holds every bound.
//! * [`FrontendName`], [`ParamName`], [`WorkflowName`] - the names only a command carries, refused with
//!   [`CommandError::BadName`]. The generic names (module, word, kind, program) and [`fs_core_value::ObjectId`] are in
//!   `fs-core-value`.
//! * [`Param`], [`ParamList`] - the value of a parameter: a text, or an ordered list of non-empty texts checked once in
//!   `ParamList::new`.
//! * [`LIMITS`], [`MAX_COMMAND_BYTES`] - the one table of bounds, and the one cap other crates import.
//! * [`encode`], [`decode`], [`CommandError`] - the canonical bytes.
//! * [`FieldReader`], [`write_field`] - the length-prefixed fields themselves, public so another canonical form on the same
//!   layout reads and writes them with this one code and the same reasons.
//!
//! * [`CommandAnswer`], [`Refusal`], [`RefusalCode`], [`encode_answer`], [`decode_answer`] - the answer of a call and its
//!   canonical bytes `fs-command-answer/1`. The answer names no part type: its output is a generic [`AnswerValue`] (a basic
//!   type and its text) and a door refuses with a [`CodeWord`]; a part converts at its own edge.
//! * [`FormatName`], [`AnswerError`] - the name of a format (the first part of a `<format>-syntax` refusal code) and the
//!   one error of an answer of a call, which carries the reasons of the shared fields whole.
//!
//! Layout: a version byte `2`, the domain tag as a length-prefixed field, the mode byte (0 act, 1 render), the target
//! tag byte (0 word, 1 object, 2 program, 3 workflow) and the target fields, each text field behind a four-byte big-endian
//! length. An object id is its 16 raw bytes; an absent frontend is a presence byte 0 and a zero-length field. Then the
//! parameter count (two bytes, big-endian), then per parameter the name as a length-prefixed field, a kind byte (0 text, 1
//! list) and the value: a text is one field, a list is a two-byte item count and that many item fields. Names strictly
//! ascending. The bytes of `fs-command/1` are not read.
//!
//! Decoding is strict: a wrong version or tag, a truncation at any point, trailing bytes, unsorted or repeated
//! parameters, an unknown tag, a breached bound and a bad name are all refused.
//!
//! No wire schema, no clock, no storage, no serde. Layer 2: depends on `fs-core-value` only.
//!
//! Pattern: Value Object - a command is plain data with one canonical form; Builder - `Command::new` is the only way in
//! and holds every bound.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod act_names;
mod answer;
mod decode;
mod encode;
mod error;
mod fields;
mod limits;
mod model;
mod names;
mod param;
mod workflow_name;

pub use act_names::{INPUT_PREFIX, SUBJECT};
pub use answer::{
    ANSWER_DOMAIN_TAG, ANSWER_VERSION, AnswerError, AnswerValue, CodeWord, CommandAnswer,
    FormatName, MAX_DETAIL, MAX_OUTPUT_TEXT, Refusal, RefusalCode, decode_answer, encode_answer,
};
pub use decode::decode;
pub use encode::encode;
pub use error::CommandError;
pub use fields::{FieldReader, write_field};
pub use limits::{LIMITS, Limits, MAX_COMMAND_BYTES};
pub use model::{Command, Mode, Target};
pub use names::{FrontendName, ParamName};
pub use param::{Param, ParamList};
pub use workflow_name::{WORKFLOW_NAME_MAX, WORKFLOW_SEGMENTS_MAX, WorkflowName};

/// The version byte that starts the canonical bytes of a command.
pub const VERSION: u8 = 2;

/// The domain tag at the start of the bytes of a command.
pub const DOMAIN_TAG: &str = "fs-command/2";
