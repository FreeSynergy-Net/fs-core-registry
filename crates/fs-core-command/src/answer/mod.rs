//! The answer of a call, `fs-command-answer/1`: one generic output value, a record or object id, or a refusal.
//!
//! A call shape, not a command: the command itself and its bytes `fs-command/1` are in the crate root. An answer carries
//! no part-specific type. Its output is a [`AnswerValue`] (a basic type and its text) that a part converts at its own edge, and a
//! door refuses with a [`CodeWord`] (a checked kebab word) that the door converts to its own code type. The reasons of the
//! length-prefixed fields are the ones of [`CommandError`](crate::CommandError), carried whole as [`AnswerError::Read`].
//!
//! Layout: see [`encode_answer`] and [`decode_answer`].
//!
//! Pattern: Value Object - closed, plain data with one canonical form.

mod code_word;
mod codec;
mod error;
mod model;
mod names;
mod value;

pub use code_word::CodeWord;
pub use codec::{decode_answer, encode_answer};
pub use error::AnswerError;
pub use model::{CommandAnswer, Refusal, RefusalCode};
pub use names::FormatName;
pub use value::{AnswerValue, MAX_OUTPUT_TEXT};

/// The version byte that starts the canonical bytes of an answer.
pub const ANSWER_VERSION: u8 = 1;

/// The domain tag at the start of the bytes of an answer.
pub const ANSWER_DOMAIN_TAG: &str = "fs-command-answer/1";

/// The longest detail text of a refusal, in bytes.
pub const MAX_DETAIL: usize = 1024;
