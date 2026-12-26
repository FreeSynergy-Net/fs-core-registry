//! `Zone`: the checked name of an IANA time zone.
//!
//! Pattern: Value object. Only the name is held; the rules (offsets, daylight saving) are not inside, because they change
//! and belong to a port of the host. Equality is by spelling and case counts: `europe/berlin` and `Europe/Berlin` are two values; the
//! host port that resolves a zone decides which spellings it knows.

use std::fmt;

use crate::problem::TimeProblem;

/// The limits of a zone name, as data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZoneLimits {
    /// The most bytes of the whole name.
    pub total_bytes: usize,
    /// The most bytes of one segment (the part between two `/`).
    pub segment_bytes: usize,
}

/// The one table of the limits of a [`Zone`].
pub const ZONE_LIMITS: ZoneLimits = ZoneLimits {
    total_bytes: 64,
    segment_bytes: 32,
};

/// A checked IANA zone name such as `UTC`, `Europe/Berlin` or `Etc/GMT+1`. The text is kept as given; case counts.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Zone(String);

impl Zone {
    /// Read a zone name: segments separated by `/`, each non-empty, of ASCII letters, digits and `_ - + .`, starting with a
    /// letter or digit.
    ///
    /// # Errors
    /// [`TimeProblem`]: `Empty`, `TooLong` (over [`ZONE_LIMITS`]) or `Character` (a wrong character, an empty segment, a
    /// segment that does not start with a letter or digit, so also `..`).
    pub fn parse(text: &str) -> Result<Self, TimeProblem> {
        if text.is_empty() {
            return Err(TimeProblem::Empty);
        }
        if text.len() > ZONE_LIMITS.total_bytes {
            return Err(TimeProblem::TooLong);
        }
        for segment in text.split('/') {
            let mut bytes = segment.bytes();
            let Some(first) = bytes.next() else {
                return Err(TimeProblem::Character);
            };
            if !first.is_ascii_alphanumeric()
                || !bytes
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'+' | b'.'))
            {
                return Err(TimeProblem::Character);
            }
            if segment.len() > ZONE_LIMITS.segment_bytes {
                return Err(TimeProblem::TooLong);
            }
        }
        Ok(Self(text.to_owned()))
    }

    /// The text of the name, as given.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Zone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
