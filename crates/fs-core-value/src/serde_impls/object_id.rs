//! `ObjectId` as serde text: the hyphenated lower-case form.
//!
//! Pattern: Adapter - written by hand; reading goes through `FromStr`, so only a UUID of version 7 is taken.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::read_text;
use crate::ObjectId;

impl Serialize for ObjectId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for ObjectId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        read_text(deserializer, "an object id (a UUID of version 7)", |text| {
            text.parse()
        })
    }
}
