//! The name of a shared object.
//!
//! Pattern: Value Object - a dotted name (`common.cancel`) checked once, then read as written. The first segment is the
//! namespace that owns the name.

use super::CheckedName;
use crate::ValueProblem;

/// The longest name of an object, in bytes.
pub const OBJECT_NAME_MAX: usize = 96;
/// The most segments the name of an object has.
pub const OBJECT_NAME_SEGMENTS_MAX: usize = 8;

/// The short, stable, readable name of a shared object (`common.cancel`, `icon.document-save`): 2 to 8 dot-separated
/// segments, each `[a-z0-9]+(-[a-z0-9]+)*`, at most 96 bytes. The first segment is the namespace. No `Default`: there is no
/// empty name.
///
/// A refusal is `Empty`, `TooLong`, `Character` (also an empty segment and a `-` at an end of a segment or twice in a row),
/// `NoNamespace` (one segment) or `TooManySegments`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectName(String);

impl CheckedName for ObjectName {
    fn parse(text: &str) -> Result<Self, ValueProblem> {
        if text.is_empty() {
            return Err(ValueProblem::Empty);
        }
        if text.len() > OBJECT_NAME_MAX {
            return Err(ValueProblem::TooLong);
        }
        let inside = |b: u8| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.');
        if !text.bytes().all(inside) {
            return Err(ValueProblem::Character);
        }
        let mut segments = 0_usize;
        for segment in text.split('.') {
            if segment.split('-').any(str::is_empty) {
                return Err(ValueProblem::Character);
            }
            segments += 1;
        }
        if segments < 2 {
            return Err(ValueProblem::NoNamespace);
        }
        if segments > OBJECT_NAME_SEGMENTS_MAX {
            return Err(ValueProblem::TooManySegments);
        }
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ObjectName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
