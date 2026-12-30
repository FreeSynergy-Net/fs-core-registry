//! The id of a program kind: the word a frontend description writes in `extends` (`net.freesynergy.Tasks`).
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]) - checked once at the edge, then read as written. It is NOT the
//! lower-case [`KindKey`](crate::KindKey) of a record kind (`task`): a program kind id keeps its case and may be longer.

use super::CheckedName;
use crate::ValueProblem;

/// The longest id of a program kind, in bytes.
pub const PROGRAM_KIND_ID_MAX: usize = 128;

/// Pattern: Value Object - the id of a program kind: 1 to [`PROGRAM_KIND_ID_MAX`] bytes, one or more parts joined by `.`, every
/// part at least one byte of ASCII letters (either case), digits, `-` or `_`, no part empty, the first byte a letter. No `Default`:
/// there is no empty program kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProgramKindId {
    id: String,
}

impl CheckedName for ProgramKindId {
    fn parse(text: &str) -> Result<Self, ValueProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(ValueProblem::Empty);
        };
        if text.len() > PROGRAM_KIND_ID_MAX {
            return Err(ValueProblem::TooLong);
        }
        let inside = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
        let formed = first.is_ascii_alphabetic()
            && text
                .split('.')
                .all(|part| !part.is_empty() && part.bytes().all(inside));
        if !formed {
            return Err(ValueProblem::Character);
        }
        Ok(Self {
            id: text.to_owned(),
        })
    }

    fn as_str(&self) -> &str {
        &self.id
    }
}

impl std::fmt::Display for ProgramKindId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.id)
    }
}
