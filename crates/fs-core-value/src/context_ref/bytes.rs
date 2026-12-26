//! The canonical bytes of a context reference.
//!
//! Pattern: Parser - a kind byte, then length-prefixed fields (four length bytes, big-endian, and the bytes), read back
//! strictly. The field layout is the one of the command bytes; it is written here once more, privately, because this
//! layer must not depend on the command crate.

use super::{CONTEXT_REF_LIMITS, ContextRef, FieldPath};
use crate::{CheckedName, InputName, StepName, ValueProblem};

const KIND_SUBJECT: u8 = 0;
const KIND_INPUT: u8 = 1;
const KIND_STEP: u8 = 2;

/// Why bytes are not the canonical form of a context reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ContextRefBytesError {
    /// The input ends inside a kind, a count, a length or a field.
    Truncated,
    /// The first byte is not 0, 1 or 2.
    UnknownKind,
    /// The segment count of a step is 0 or over the limit.
    BadCount,
    /// A field is longer than a name may be.
    FieldTooLong,
    /// A field is not UTF-8 text.
    NotText,
    /// Bytes remain after the reference.
    TrailingBytes,
    /// A field is text, but not what its name rule allows.
    Value(ValueProblem),
}

impl std::fmt::Display for ContextRefBytesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Truncated => f.write_str("context-ref-bytes-truncated"),
            Self::UnknownKind => f.write_str("context-ref-bytes-unknown-kind"),
            Self::BadCount => f.write_str("context-ref-bytes-bad-count"),
            Self::FieldTooLong => f.write_str("context-ref-bytes-field-too-long"),
            Self::NotText => f.write_str("context-ref-bytes-not-text"),
            Self::TrailingBytes => f.write_str("context-ref-bytes-trailing-bytes"),
            Self::Value(problem) => problem.fmt(f),
        }
    }
}

impl std::error::Error for ContextRefBytesError {}

impl From<ValueProblem> for ContextRefBytesError {
    fn from(problem: ValueProblem) -> Self {
        Self::Value(problem)
    }
}

fn write_field(out: &mut Vec<u8>, text: &str) {
    let length = u32::try_from(text.len()).expect("a name is at most 63 bytes");
    out.extend_from_slice(&length.to_be_bytes());
    out.extend_from_slice(text.as_bytes());
}

pub(super) fn encode(reference: &ContextRef) -> Vec<u8> {
    let mut out = Vec::new();
    match reference {
        ContextRef::Subject => out.push(KIND_SUBJECT),
        ContextRef::Input(name) => {
            out.push(KIND_INPUT);
            write_field(&mut out, name.as_str());
        }
        ContextRef::Step { step, field } => {
            out.push(KIND_STEP);
            write_field(&mut out, step.as_str());
            out.push(u8::try_from(field.segments().len()).expect("at most 4 segments"));
            for segment in field.segments() {
                write_field(&mut out, segment);
            }
        }
    }
    out
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], ContextRefBytesError> {
        if self.0.len() < count {
            return Err(ContextRefBytesError::Truncated);
        }
        let (taken, rest) = self.0.split_at(count);
        self.0 = rest;
        Ok(taken)
    }

    fn byte(&mut self) -> Result<u8, ContextRefBytesError> {
        Ok(self.take(1)?[0])
    }

    fn text(&mut self) -> Result<&'a str, ContextRefBytesError> {
        let prefix = self.take(4)?;
        let length = u32::from_be_bytes([prefix[0], prefix[1], prefix[2], prefix[3]]) as usize;
        if length > CONTEXT_REF_LIMITS.segment_bytes {
            return Err(ContextRefBytesError::FieldTooLong);
        }
        std::str::from_utf8(self.take(length)?).map_err(|_| ContextRefBytesError::NotText)
    }
}

pub(super) fn decode(bytes: &[u8]) -> Result<ContextRef, ContextRefBytesError> {
    let mut reader = Reader(bytes);
    let reference = match reader.byte()? {
        KIND_SUBJECT => ContextRef::Subject,
        KIND_INPUT => ContextRef::Input(InputName::parse(reader.text()?)?),
        KIND_STEP => {
            let step = StepName::parse(reader.text()?)?;
            let count = usize::from(reader.byte()?);
            if count == 0 || count > CONTEXT_REF_LIMITS.field_segments {
                return Err(ContextRefBytesError::BadCount);
            }
            let mut segments = Vec::with_capacity(count);
            for _ in 0..count {
                segments.push(reader.text()?);
            }
            ContextRef::step(step, FieldPath::from_segments(segments)?)?
        }
        _ => return Err(ContextRefBytesError::UnknownKind),
    };
    if reader.0.is_empty() {
        Ok(reference)
    } else {
        Err(ContextRefBytesError::TrailingBytes)
    }
}
