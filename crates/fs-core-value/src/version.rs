//! An exact version of a package, as Semantic Versioning 2.0.0 writes it (without build metadata).
//!
//! Pattern: Value Object - parsed once, compared by the precedence rules of the standard.

use std::cmp::Ordering;

use crate::ValueProblem;

/// The longest version text, in bytes.
pub const VERSION_MAX: usize = 64;

/// One dot-separated identifier of a pre-release. A number sorts before a word; numbers by value, words by their bytes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Identifier {
    Number(u64),
    Word(String),
}

/// One identifier of a pre-release as read: a number or a word (`rc`, `beta-2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreReleaseId<'a> {
    /// A whole number (no leading zero).
    Number(u64),
    /// Any other identifier, as written.
    Word(&'a str),
}

/// The FreeSynergy package version (not the native version of a system package: a `~` pre-release or an epoch of an rpm or
/// deb stays a system version of the package tool).
///
/// `major.minor.patch` with an optional pre-release (`1.2.3-rc.2`), the precedence of `SemVer` 2.0.0: a pre-release is older than
/// the release it precedes; build metadata (`+...`) is refused, a version names one build of nothing else. No leading zeros in a
/// number.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Version {
    core: (u64, u64, u64),
    pre: Vec<Identifier>,
}

fn number(part: &str) -> Result<u64, ValueProblem> {
    if part.is_empty() {
        return Err(ValueProblem::Empty);
    }
    if !part.bytes().all(|b| b.is_ascii_digit()) || (part.len() > 1 && part.starts_with('0')) {
        return Err(ValueProblem::Character);
    }
    part.parse().map_err(|_| ValueProblem::OutOfRange)
}

fn identifier(part: &str) -> Result<Identifier, ValueProblem> {
    if part.is_empty() {
        return Err(ValueProblem::Empty);
    }
    if !part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return Err(ValueProblem::Character);
    }
    if part.bytes().all(|b| b.is_ascii_digit()) {
        return number(part).map(Identifier::Number);
    }
    Ok(Identifier::Word(part.to_owned()))
}

impl Version {
    /// A release without a pre-release part.
    #[must_use]
    pub const fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            core: (major, minor, patch),
            pre: Vec::new(),
        }
    }

    /// Reads `1.2.3` or `1.2.3-rc.2`.
    ///
    /// # Errors
    /// `Empty` (a missing part), `TooLong`, `Character` (a sign other than digits, letters, `-` and `.`, a leading zero, build
    /// metadata) or `OutOfRange` (a number above `u64`).
    pub fn parse(text: &str) -> Result<Self, ValueProblem> {
        if text.is_empty() {
            return Err(ValueProblem::Empty);
        }
        if text.len() > VERSION_MAX {
            return Err(ValueProblem::TooLong);
        }
        let (core, pre) = match text.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (text, None),
        };
        let mut parts = core.split('.');
        let (major, minor, patch) = (
            number(parts.next().unwrap_or_default())?,
            number(parts.next().unwrap_or_default())?,
            number(parts.next().unwrap_or_default())?,
        );
        if parts.next().is_some() {
            return Err(ValueProblem::Character);
        }
        let pre = pre
            .map(|text| {
                text.split('.')
                    .map(identifier)
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?
            .unwrap_or_default();
        Ok(Self {
            core: (major, minor, patch),
            pre,
        })
    }

    /// The three numbers.
    #[must_use]
    pub const fn core(&self) -> (u64, u64, u64) {
        self.core
    }

    /// The identifiers of the pre-release in order (`rc.2` gives `Word("rc")`, `Number(2)`); empty for a release.
    pub fn pre_release(&self) -> impl Iterator<Item = PreReleaseId<'_>> {
        self.pre.iter().map(|one| match one {
            Identifier::Number(n) => PreReleaseId::Number(*n),
            Identifier::Word(w) => PreReleaseId::Word(w),
        })
    }

    /// Whether this is a pre-release.
    #[must_use]
    pub fn is_pre_release(&self) -> bool {
        !self.pre.is_empty()
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.core
            .cmp(&other.core)
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            })
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.core.0, self.core.1, self.core.2)?;
        for (index, one) in self.pre.iter().enumerate() {
            f.write_str(if index == 0 { "-" } else { "." })?;
            match one {
                Identifier::Number(n) => write!(f, "{n}")?,
                Identifier::Word(w) => f.write_str(w)?,
            }
        }
        Ok(())
    }
}
