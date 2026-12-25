//! `Reference` as serde text: its normal form.
//!
//! Pattern: Adapter - written by hand; reading goes through `Reference::parse`, so a relative or broken IRI is refused and
//! another spelling of an id is read to the same normal form.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::read_text;
use crate::Reference;

impl Serialize for Reference {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Reference {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        read_text(deserializer, "an absolute IRI", Self::parse)
    }
}
