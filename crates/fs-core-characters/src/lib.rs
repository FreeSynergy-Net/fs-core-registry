//! `fs-core-characters`: the ONE complete list of the Unicode format characters (general category `Cf`), as of Unicode 16, and the
//! named subset of the bidirectional controls.
//!
//! The standard library has no category table, so the list is written out here once. Every crate of ours that must refuse or escape
//! invisible characters asks this crate instead of keeping a list of its own. Layer 0, no dependency.
//!
//! Pattern: Guard.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod bidi;
mod format;

pub use bidi::is_bidi_control;
pub use format::{FORMAT_RANGES, is_format_character};
