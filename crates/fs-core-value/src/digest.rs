//! A SHA-256 digest as a value.
//!
//! Pattern: Value Object - 32 bytes, written as 64 lower-case hex characters; equality is constant-time, so a digest compare
//! never leaks where two differ.

use crate::ValueProblem;

/// The length of a digest in bytes.
pub const DIGEST_LEN: usize = 32;

/// A SHA-256 digest: exactly 32 bytes. This crate computes nothing; it holds, writes, reads and compares the value.
#[derive(Clone, Copy)]
pub struct Digest([u8; DIGEST_LEN]);

impl Digest {
    /// The digest of these 32 bytes.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; DIGEST_LEN]) -> Self {
        Self(bytes)
    }

    /// Reads exactly 64 lower-case hex characters.
    ///
    /// # Errors
    /// `Empty`, `TooLong` or `OutOfRange` (not 64 characters), `Character` (a character other than `0-9a-f`).
    pub fn parse(text: &str) -> Result<Self, ValueProblem> {
        if text.is_empty() {
            return Err(ValueProblem::Empty);
        }
        match text.len().cmp(&(DIGEST_LEN * 2)) {
            std::cmp::Ordering::Greater => return Err(ValueProblem::TooLong),
            std::cmp::Ordering::Less => return Err(ValueProblem::OutOfRange),
            std::cmp::Ordering::Equal => {}
        }
        let nibble = |b: u8| match b {
            b'0'..=b'9' => Ok(b - b'0'),
            b'a'..=b'f' => Ok(b - b'a' + 10),
            _ => Err(ValueProblem::Character),
        };
        let mut bytes = [0_u8; DIGEST_LEN];
        for (slot, pair) in bytes.iter_mut().zip(text.as_bytes().as_chunks::<2>().0) {
            *slot = nibble(pair[0])? << 4 | nibble(pair[1])?;
        }
        Ok(Self(bytes))
    }

    /// The 32 bytes.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; DIGEST_LEN] {
        &self.0
    }
}

impl PartialEq for Digest {
    fn eq(&self, other: &Self) -> bool {
        self.0
            .iter()
            .zip(&other.0)
            .fold(0_u8, |seen, (a, b)| seen | (a ^ b))
            == 0
    }
}

impl Eq for Digest {}

impl std::hash::Hash for Digest {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl std::fmt::Display for Digest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.iter().try_for_each(|b| write!(f, "{b:02x}"))
    }
}

impl std::fmt::Debug for Digest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Digest({self})")
    }
}
