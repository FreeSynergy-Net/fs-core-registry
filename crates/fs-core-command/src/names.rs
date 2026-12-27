//! The names of a command: the frontend a program opens in and the name of a parameter.
//!
//! Pattern: Value Object - checked once, then read as written. Each is a kebab word ([`check_kebab`]) and its own type, so a
//! parameter name can never be passed where a frontend is meant.

use std::fmt;

use crate::CommandError;
use fs_core_value::check_kebab;

macro_rules! kebab_name {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(pub(crate) String);

        impl $name {
            /// The name `text`, kept as written.
            ///
            /// # Errors
            /// [`CommandError::BadName`] when `text` is not a kebab word.
            pub fn parse(text: &str) -> Result<Self, CommandError> {
                check_kebab(text).map_err(|_| CommandError::BadName)?;
                Ok(Self(text.to_owned()))
            }

            /// The name as text.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

kebab_name!(
    /// The name of a frontend a program opens in.
    FrontendName
);
kebab_name!(
    /// The name of a parameter; a command holds each at most once.
    ParamName
);
