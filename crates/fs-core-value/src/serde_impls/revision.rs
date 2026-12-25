//! `Revision` as a serde number: the `u64`, 0 refused.
//!
//! Pattern: Adapter - written by hand; reading goes through `Revision::try_from`.

use std::fmt;

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::Revision;

impl Serialize for Revision {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u64(self.number())
    }
}

/// Reads a whole number that is not 0.
struct NumberVisitor;

impl Visitor<'_> for NumberVisitor {
    type Value = Revision;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a revision (a whole number above 0)")
    }

    fn visit_u64<E: de::Error>(self, number: u64) -> Result<Revision, E> {
        Revision::try_from(number).map_err(E::custom)
    }

    fn visit_i64<E: de::Error>(self, number: i64) -> Result<Revision, E> {
        u64::try_from(number)
            .map_err(|_| E::custom(crate::ValueProblem::OutOfRange))
            .and_then(|number| self.visit_u64(number))
    }
}

impl<'de> Deserialize<'de> for Revision {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_u64(NumberVisitor)
    }
}
