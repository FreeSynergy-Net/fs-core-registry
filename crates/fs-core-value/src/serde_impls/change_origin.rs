//! `ChangeOrigin` as a serde map: `person`, `program`, `instance`, `device`.
//!
//! Pattern: Adapter - written by hand; reading goes through `ChangeOrigin::new`, so every part is one checked line. All
//! four keys are written (`null` for a part that is not said) and all four are needed; an unknown key and a key twice are refused.

use std::fmt;

use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{once, required};
use crate::{ChangeOrigin, Reference};

const FIELDS: &[&str] = &["person", "program", "instance", "device"];

impl Serialize for ChangeOrigin {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("ChangeOrigin", FIELDS.len())?;
        state.serialize_field("person", &self.person())?;
        state.serialize_field("program", &self.program())?;
        state.serialize_field("instance", &self.instance())?;
        state.serialize_field("device", &self.device())?;
        state.end()
    }
}

/// Reads the map of a change origin.
struct OriginVisitor;

impl<'de> Visitor<'de> for OriginVisitor {
    type Value = ChangeOrigin;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a change origin (person, program, instance, device)")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<ChangeOrigin, A::Error> {
        let mut person = None;
        let (mut program, mut instance, mut device) = (None, None, None);
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "person" => once::<Option<Reference>, _>(&mut person, map.next_value()?, "person")?,
                "program" => once::<Option<String>, _>(&mut program, map.next_value()?, "program")?,
                "instance" => {
                    once::<Option<String>, _>(&mut instance, map.next_value()?, "instance")?;
                }
                "device" => once::<Option<String>, _>(&mut device, map.next_value()?, "device")?,
                _ => return Err(de::Error::unknown_field(&key, FIELDS)),
            }
        }
        let text =
            |slot: Option<Option<String>>, key| required(slot, key).map(Option::unwrap_or_default);
        ChangeOrigin::new(
            required(person, "person")?,
            &text(program, "program")?,
            &text(instance, "instance")?,
            &text(device, "device")?,
        )
        .map_err(de::Error::custom)
    }
}

impl<'de> Deserialize<'de> for ChangeOrigin {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_struct("ChangeOrigin", FIELDS, OriginVisitor)
    }
}
