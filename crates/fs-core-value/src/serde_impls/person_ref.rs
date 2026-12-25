//! `PartyKind` and `PersonRef` as serde forms: the word of the kind, and a map `id`, `kind`, `frozen_copy`.
//!
//! Pattern: Adapter - written by hand. The kind is read from its word and every other word is refused; the map needs all
//! three keys (`frozen_copy` may be `null`), refuses an unknown key and a key twice.

use std::fmt;

use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{once, read_text, required};
use crate::{ObjectId, PartyKind, PersonRef, Reference, ValueProblem};

const FIELDS: &[&str] = &["id", "kind", "frozen_copy"];

impl Serialize for PartyKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.word())
    }
}

impl<'de> Deserialize<'de> for PartyKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        read_text(deserializer, "a party kind word", |word| {
            Self::from_word(word).ok_or(ValueProblem::NotInList)
        })
    }
}

impl Serialize for PersonRef {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("PersonRef", FIELDS.len())?;
        state.serialize_field("id", &self.id)?;
        state.serialize_field("kind", &self.kind)?;
        state.serialize_field("frozen_copy", &self.frozen_copy)?;
        state.end()
    }
}

/// Reads the map of a person reference.
struct PersonVisitor;

impl<'de> Visitor<'de> for PersonVisitor {
    type Value = PersonRef;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a person reference (id, kind, frozen_copy)")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<PersonRef, A::Error> {
        let (mut id, mut kind, mut frozen_copy) = (None, None, None);
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "id" => once::<Reference, _>(&mut id, map.next_value()?, "id")?,
                "kind" => once::<PartyKind, _>(&mut kind, map.next_value()?, "kind")?,
                "frozen_copy" => {
                    once::<Option<ObjectId>, _>(
                        &mut frozen_copy,
                        map.next_value()?,
                        "frozen_copy",
                    )?;
                }
                _ => return Err(de::Error::unknown_field(&key, FIELDS)),
            }
        }
        Ok(PersonRef {
            id: required(id, "id")?,
            kind: required(kind, "kind")?,
            frozen_copy: required(frozen_copy, "frozen_copy")?,
        })
    }
}

impl<'de> Deserialize<'de> for PersonRef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_struct("PersonRef", FIELDS, PersonVisitor)
    }
}
