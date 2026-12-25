//! `ProfileName` and `ObjectName` as serde strings.
//!
//! Pattern: Adapter - written by hand; reading goes through the parser of the name, so a refused name is refused here too.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::read_text;
use crate::{CheckedName, ObjectName, ProfileName};

impl Serialize for ProfileName {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ProfileName {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        read_text(deserializer, "a permit profile name", Self::parse)
    }
}

impl Serialize for ObjectName {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ObjectName {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        read_text(deserializer, "the dotted name of an object", Self::parse)
    }
}
