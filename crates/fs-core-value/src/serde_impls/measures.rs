//! `Amount`, `UnitRef` and `Quantity` as serde text: the string the type writes (`1.50`, `GRM`, `250 GRM`).
//!
//! Pattern: Adapter - written by hand; reading goes through the parser of the value.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::read_text;
use crate::{Amount, Quantity, UnitRef};

impl Serialize for Amount {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Amount {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        read_text(
            deserializer,
            "an exact decimal amount (`-1.50`)",
            Self::parse,
        )
    }
}

impl Serialize for UnitRef {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for UnitRef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        read_text(
            deserializer,
            "a unit code (UN/ECE Recommendation 20 shape)",
            Self::parse,
        )
    }
}

impl Serialize for Quantity {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Quantity {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        read_text(deserializer, "a quantity (`250 GRM`)", Self::parse)
    }
}
