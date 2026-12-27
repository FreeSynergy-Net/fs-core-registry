//! The name of a package.
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]) - text checked once, then read as written; safe as a file name.

use super::CheckedName;
use crate::ValueProblem;

/// The longest name of a package, in bytes.
pub const PACKAGE_NAME_MAX: usize = 128;

/// The name of a package (an `AppStream` id such as `org.example.App`): 1 to [`PACKAGE_NAME_MAX`] bytes of `A-Z a-z 0-9 . _ -`,
/// not starting with `.` or `-`, so it is safe as a file name. Case is kept as written. No `Default`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PackageName(String);

impl CheckedName for PackageName {
    fn parse(text: &str) -> Result<Self, ValueProblem> {
        if text.is_empty() {
            return Err(ValueProblem::Empty);
        }
        if text.len() > PACKAGE_NAME_MAX {
            return Err(ValueProblem::TooLong);
        }
        let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
        if !text.chars().all(plain) || text.starts_with(['.', '-']) {
            return Err(ValueProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for PackageName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
