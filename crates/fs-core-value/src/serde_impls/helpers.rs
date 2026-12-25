//! The small readers the serde forms share.
//!
//! Pattern: Adapter helpers - one string read through a parser, and the rule of a map key (once, and required).

use std::fmt;
use std::marker::PhantomData;

use serde::de::{self, Deserializer, Visitor};

use crate::ValueProblem;

/// Reads one string and makes the value of it with `parse`; a refusal becomes the message key of its problem.
struct TextVisitor<T> {
    expecting: &'static str,
    parse: fn(&str) -> Result<T, ValueProblem>,
    value: PhantomData<T>,
}

impl<T> Visitor<'_> for TextVisitor<T> {
    type Value = T;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.expecting)
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<T, E> {
        (self.parse)(text).map_err(E::custom)
    }
}

/// Deserializes a string through `parse`.
pub(super) fn read_text<'de, D, T>(
    deserializer: D,
    expecting: &'static str,
    parse: fn(&str) -> Result<T, ValueProblem>,
) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_str(TextVisitor {
        expecting,
        parse,
        value: PhantomData,
    })
}

/// Stores the value of a field once; a second value of the same key is refused.
pub(super) fn once<T, E: de::Error>(
    slot: &mut Option<T>,
    value: T,
    key: &'static str,
) -> Result<(), E> {
    if slot.replace(value).is_some() {
        return Err(E::duplicate_field(key));
    }
    Ok(())
}

/// The value of a field that must be there.
pub(super) fn required<T, E: de::Error>(slot: Option<T>, key: &'static str) -> Result<T, E> {
    slot.ok_or_else(|| E::missing_field(key))
}
