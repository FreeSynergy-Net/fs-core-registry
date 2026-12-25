//! `ObjectId`: the one id of an object of the family.
//!
//! Pattern: Value Object - 16 bytes, a UUID of version 7 by construction (RFC 9562); reading text makes only version 7
//! and never the nil id. This crate never makes a fresh id: whoever creates objects does.

use crate::{BasicType, BasicValue, ValueProblem};

/// The id of an object: a UUID of version 7, 16 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectId([u8; 16]);

impl ObjectId {
    /// The id of 16 bytes; only version 7 is accepted.
    ///
    /// # Errors
    /// [`ValueProblem::BadId`] for the nil id and for any other version.
    pub fn from_bytes(bytes: [u8; 16]) -> Result<Self, ValueProblem> {
        if bytes == [0; 16] || bytes[6] >> 4 != 7 {
            return Err(ValueProblem::BadId);
        }
        Ok(Self(bytes))
    }

    /// The 16 bytes, for the wire.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}

/// The hyphenated lower-case text.
impl std::fmt::Display for ObjectId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (index, byte) in self.0.iter().enumerate() {
            if matches!(index, 4 | 6 | 8 | 10) {
                f.write_str("-")?;
            }
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

/// The 16 bytes of a UUID from its hyphenated form (8-4-4-4-12) or its simple form (32 digits), either of them in braces
/// or with a leading `urn:uuid:`; upper or lower case.
fn digits(text: &str) -> Option<[u8; 16]> {
    let text = text.strip_prefix("urn:uuid:").unwrap_or(text);
    let text = text
        .strip_prefix('{')
        .and_then(|inner| inner.strip_suffix('}'))
        .unwrap_or(text);
    let hyphenated = text.len() == 36;
    if !hyphenated && text.len() != 32 {
        return None;
    }
    let mut nibbles = Vec::with_capacity(32);
    for (index, byte) in text.bytes().enumerate() {
        if hyphenated && matches!(index, 8 | 13 | 18 | 23) {
            if byte != b'-' {
                return None;
            }
            continue;
        }
        nibbles.push(char::from(byte).to_digit(16)?);
    }
    let mut bytes = [0_u8; 16];
    for (slot, pair) in bytes.iter_mut().zip(nibbles.chunks(2)) {
        *slot = u8::try_from(pair[0] * 16 + pair[1]).ok()?;
    }
    Some(bytes)
}

/// Reads the text forms of a UUID (hyphenated, simple, braced, also with a leading `urn:uuid:`); version 7 only.
impl std::str::FromStr for ObjectId {
    type Err = ValueProblem;

    fn from_str(text: &str) -> Result<Self, ValueProblem> {
        digits(text)
            .ok_or(ValueProblem::BadId)
            .and_then(Self::from_bytes)
    }
}

impl BasicValue for ObjectId {
    const KIND: BasicType = BasicType::ObjectId;

    fn parse(typed: &str) -> Result<Self, ValueProblem> {
        typed.trim().parse()
    }

    fn canonical(&self) -> String {
        self.to_string()
    }
}
