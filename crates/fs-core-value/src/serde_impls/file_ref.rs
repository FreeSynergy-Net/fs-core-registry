//! `FileRef` as a serde map: `iri`, `sha256` (64 lower-case hex digits), `media_type`.
//!
//! Pattern: Adapter - written by hand; the parts are read through their own parsers. The checksum is read as exactly 64
//! lower-case hex digits: `OutOfRange` for another length, `Character` for any other character. All three keys are needed;
//! an unknown key and a key twice are refused.

use std::fmt;

use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{once, read_text, required};
use crate::{FileRef, MediaType, Reference, ValueProblem};

const FIELDS: &[&str] = &["iri", "sha256", "media_type"];

/// The 32 bytes of a checksum as text.
struct Sha256Text<'a>(&'a [u8; 32]);

impl fmt::Display for Sha256Text<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

impl Serialize for Sha256Text<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// The checksum of 64 lower-case hex digits.
struct Sha256Bytes([u8; 32]);

impl<'de> Deserialize<'de> for Sha256Bytes {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        read_text(
            deserializer,
            "a SHA-256 of 64 lower-case hex digits",
            |text| {
                if text.len() != 64 {
                    return Err(ValueProblem::OutOfRange);
                }
                let mut bytes = [0_u8; 32];
                for (slot, pair) in bytes.iter_mut().zip(text.as_bytes().chunks(2)) {
                    let digit = |c: u8| match c {
                        b'0'..=b'9' => Ok(c - b'0'),
                        b'a'..=b'f' => Ok(c - b'a' + 10),
                        _ => Err(ValueProblem::Character),
                    };
                    *slot = digit(pair[0])? * 16 + digit(pair[1])?;
                }
                Ok(Sha256Bytes(bytes))
            },
        )
    }
}

impl Serialize for FileRef {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("FileRef", FIELDS.len())?;
        state.serialize_field("iri", &self.iri)?;
        state.serialize_field("sha256", &Sha256Text(&self.sha256))?;
        state.serialize_field("media_type", &self.media_type)?;
        state.end()
    }
}

/// Reads the map of a file reference.
struct FileVisitor;

impl<'de> Visitor<'de> for FileVisitor {
    type Value = FileRef;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a file reference (iri, sha256, media_type)")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<FileRef, A::Error> {
        let (mut iri, mut sha256, mut media_type) = (None, None, None);
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "iri" => once::<Reference, _>(&mut iri, map.next_value()?, "iri")?,
                "sha256" => once::<Sha256Bytes, _>(&mut sha256, map.next_value()?, "sha256")?,
                "media_type" => {
                    once::<MediaType, _>(&mut media_type, map.next_value()?, "media_type")?;
                }
                _ => return Err(de::Error::unknown_field(&key, FIELDS)),
            }
        }
        Ok(FileRef {
            iri: required(iri, "iri")?,
            sha256: required(sha256, "sha256")?.0,
            media_type: required(media_type, "media_type")?,
        })
    }
}

impl<'de> Deserialize<'de> for FileRef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_struct("FileRef", FIELDS, FileVisitor)
    }
}
