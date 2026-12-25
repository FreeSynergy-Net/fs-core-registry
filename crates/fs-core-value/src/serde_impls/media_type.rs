//! `MediaType` as serde text: `type/subtype` in lower case.
//!
//! Pattern: Adapter - written by hand; reading goes through `MediaType::parse`.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::read_text;
use crate::MediaType;

impl Serialize for MediaType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for MediaType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        read_text(deserializer, "a media type (type/subtype)", Self::parse)
    }
}
