//! `ActivityKind` as a serde form: the word, read through `parse`.
//!
//! Pattern: Adapter - written by hand; every text that is not a word of the list is refused.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::read_text;
use crate::ActivityKind;

impl Serialize for ActivityKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ActivityKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        read_text(deserializer, "an activity word", ActivityKind::parse)
    }
}
