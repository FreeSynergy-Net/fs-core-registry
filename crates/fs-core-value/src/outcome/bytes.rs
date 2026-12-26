//! The canonical bytes of an outcome.
//!
//! Pattern: Parser - a kind byte, then the one field the kind carries, read back strictly. A word is four length bytes
//! (big-endian) and the bytes; this is the field layout of the command bytes, written here once more, privately, because
//! this layer must not depend on the command crate.

use super::{OUTCOME_LIMITS, Outcome, Pending, Reason};
use crate::{CheckedName, ObjectId, ValueProblem};

const KIND_YES: u8 = 0;
const KIND_NO: u8 = 1;
const KIND_NOTHING: u8 = 2;
const KIND_NOT_YET: u8 = 3;

/// Why bytes are not the canonical form of an outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum OutcomeBytesError {
    /// The input ends inside a kind, a presence byte, an id, a length or a word.
    Truncated,
    /// The first byte is not 0, 1, 2 or 3.
    UnknownKind,
    /// The presence byte of a yes is not 0 or 1.
    BadPresence,
    /// A word is longer than a name may be.
    FieldTooLong,
    /// A word is not UTF-8 text.
    NotText,
    /// Bytes remain after the outcome.
    TrailingBytes,
    /// A field is there, but not what its value rule allows.
    Value(ValueProblem),
}

impl std::fmt::Display for OutcomeBytesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Truncated => f.write_str("outcome-bytes-truncated"),
            Self::UnknownKind => f.write_str("outcome-bytes-unknown-kind"),
            Self::BadPresence => f.write_str("outcome-bytes-bad-presence"),
            Self::FieldTooLong => f.write_str("outcome-bytes-field-too-long"),
            Self::NotText => f.write_str("outcome-bytes-not-text"),
            Self::TrailingBytes => f.write_str("outcome-bytes-trailing-bytes"),
            Self::Value(problem) => problem.fmt(f),
        }
    }
}

impl std::error::Error for OutcomeBytesError {}

impl From<ValueProblem> for OutcomeBytesError {
    fn from(problem: ValueProblem) -> Self {
        Self::Value(problem)
    }
}

fn write_field(out: &mut Vec<u8>, text: &str) {
    let length = u32::try_from(text.len()).expect("a word is at most 63 bytes");
    out.extend_from_slice(&length.to_be_bytes());
    out.extend_from_slice(text.as_bytes());
}

pub(super) fn encode(outcome: &Outcome) -> Vec<u8> {
    let mut out = Vec::new();
    match outcome {
        Outcome::Yes(None) => out.extend_from_slice(&[KIND_YES, 0]),
        Outcome::Yes(Some(id)) => {
            out.extend_from_slice(&[KIND_YES, 1]);
            out.extend_from_slice(id.as_bytes());
        }
        Outcome::No(reason) => {
            out.push(KIND_NO);
            write_field(&mut out, reason.as_str());
        }
        Outcome::Nothing => out.push(KIND_NOTHING),
        Outcome::NotYet(pending) => {
            out.push(KIND_NOT_YET);
            write_field(&mut out, pending.as_str());
        }
    }
    out
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], OutcomeBytesError> {
        if self.0.len() < count {
            return Err(OutcomeBytesError::Truncated);
        }
        let (taken, rest) = self.0.split_at(count);
        self.0 = rest;
        Ok(taken)
    }

    fn byte(&mut self) -> Result<u8, OutcomeBytesError> {
        Ok(self.take(1)?[0])
    }

    fn text(&mut self) -> Result<&'a str, OutcomeBytesError> {
        let prefix = self.take(4)?;
        let length = u32::from_be_bytes([prefix[0], prefix[1], prefix[2], prefix[3]]) as usize;
        if length > OUTCOME_LIMITS.name_bytes {
            return Err(OutcomeBytesError::FieldTooLong);
        }
        std::str::from_utf8(self.take(length)?).map_err(|_| OutcomeBytesError::NotText)
    }
}

pub(super) fn decode(bytes: &[u8]) -> Result<Outcome, OutcomeBytesError> {
    let mut reader = Reader(bytes);
    let outcome = match reader.byte()? {
        KIND_YES => match reader.byte()? {
            0 => Outcome::Yes(None),
            1 => {
                let mut id = [0; 16];
                id.copy_from_slice(reader.take(16)?);
                Outcome::Yes(Some(ObjectId::from_bytes(id)?))
            }
            _ => return Err(OutcomeBytesError::BadPresence),
        },
        KIND_NO => Outcome::No(Reason::parse(reader.text()?)?),
        KIND_NOTHING => Outcome::Nothing,
        KIND_NOT_YET => Outcome::NotYet(Pending::parse(reader.text()?)?),
        _ => return Err(OutcomeBytesError::UnknownKind),
    };
    if reader.0.is_empty() {
        Ok(outcome)
    } else {
        Err(OutcomeBytesError::TrailingBytes)
    }
}
