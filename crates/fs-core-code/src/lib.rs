//! `fs-core-code`: what went wrong, as a code with typed parameters, never a sentence.
//!
//! Every crate that reports a failure names its own enum of stable codes ([`ErrorCode`]) and carries it with typed parameters
//! ([`Coded`]); the program words it in its MessageFormat 2 files under the key [`message_key`]. A report that holds codes of many
//! crates erases the enum and keeps prefix, name and parameters ([`Code`]). Parameter keys are `String`; `message_key` is a free
//! function (no default methods in the trait). Layer 0: one dependency, `fs-core-characters` (the list of format characters), which has none.
//!
//! Pattern: Value object (`Coded`, `Code`, `Param`) + a catalog per enum (`ErrorCode`).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod code;

pub use code::{Code, Coded, ErrorCode, Param, message_key};
