//! The parts of the answer of a call that only name and refuse: [`FormatName`] and [`AnswerError`].
//!
//! The answer itself (its canonical bytes `fs-command-answer/1`) is still written by the connector contract, because it
//! names two part-specific types, a window state and a door code. The reasons of the length-prefixed fields are the ones
//! of [`CommandError`](crate::CommandError), carried whole as [`AnswerError::Read`].
//!
//! Pattern: Value Object - closed, plain data.

mod error;
mod names;

pub use error::AnswerError;
pub use names::FormatName;
