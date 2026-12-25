//! The writing and reading of length-prefixed fields, shared by every canonical form built on the same layout.
//!
//! A field is a four-byte big-endian length and then that many bytes. [`write_field`] appends one; [`FieldReader`] takes
//! them back one at a time, strictly: a short input, an over-long field, text that is not UTF-8 and trailing bytes are
//! each refused with their reason in [`CommandError`], and these reasons are defined once, here.
//!
//! Pattern: Parser - a cursor over the bytes that takes one length-prefixed field at a time.

use std::fmt::Write;

use fs_core_value::ObjectId;

use crate::CommandError;

/// Append `bytes` to `out` as one field: four length bytes (big-endian), then the bytes.
///
/// # Errors
/// [`CommandError::FieldTooLong`] when `bytes` is longer than `max`.
pub fn write_field(out: &mut Vec<u8>, bytes: &[u8], max: usize) -> Result<(), CommandError> {
    if bytes.len() > max {
        return Err(CommandError::FieldTooLong);
    }
    let length = u32::try_from(bytes.len()).map_err(|_| CommandError::FieldTooLong)?;
    out.extend_from_slice(&length.to_be_bytes());
    out.extend_from_slice(bytes);
    Ok(())
}

/// The name fields hold at most this many bytes (a kebab word is 63).
pub(crate) const NAME_MAX: usize = 63;

/// A cursor over canonical bytes that takes one value at a time and moves on.
#[derive(Debug, Clone, Copy)]
pub struct FieldReader<'a>(&'a [u8]);

impl<'a> FieldReader<'a> {
    /// A reader at the start of `bytes`.
    #[must_use]
    pub fn new(bytes: &'a [u8]) -> Self {
        Self(bytes)
    }

    /// One byte.
    ///
    /// # Errors
    /// [`CommandError::Truncated`] when no byte is left.
    pub fn byte(&mut self) -> Result<u8, CommandError> {
        let (first, rest) = self.0.split_first().ok_or(CommandError::Truncated)?;
        self.0 = rest;
        Ok(*first)
    }

    /// The next `count` bytes as they are.
    ///
    /// # Errors
    /// [`CommandError::Truncated`] when fewer are left.
    pub fn take(&mut self, count: usize) -> Result<&'a [u8], CommandError> {
        if self.0.len() < count {
            return Err(CommandError::Truncated);
        }
        let (taken, rest) = self.0.split_at(count);
        self.0 = rest;
        Ok(taken)
    }

    /// One field of at most `max` bytes.
    ///
    /// # Errors
    /// [`CommandError::Truncated`] when the input ends inside the length or the field; [`CommandError::FieldTooLong`] when the length is over `max`.
    pub fn field(&mut self, max: usize) -> Result<&'a [u8], CommandError> {
        let prefix = self.take(4)?;
        let length = u32::from_be_bytes([prefix[0], prefix[1], prefix[2], prefix[3]]) as usize;
        if length > max {
            return Err(CommandError::FieldTooLong);
        }
        self.take(length)
    }

    /// One field of at most `max` bytes, as UTF-8 text.
    ///
    /// # Errors
    /// As for [`field`](Self::field), and [`CommandError::NotText`] when the bytes are not UTF-8.
    pub fn text(&mut self, max: usize) -> Result<&'a str, CommandError> {
        std::str::from_utf8(self.field(max)?).map_err(|_| CommandError::NotText)
    }

    /// The next 16 bytes as an object id.
    ///
    /// # Errors
    /// [`CommandError::Truncated`] when fewer are left; [`CommandError::BadObjectId`] when they are not a UUID of version 7.
    pub fn object_id(&mut self) -> Result<ObjectId, CommandError> {
        let bytes = self.take(16)?;
        let hex = bytes.iter().fold(String::new(), |mut out, b| {
            let _ = write!(out, "{b:02x}");
            out
        });
        let text = format!(
            "{}-{}-{}-{}-{}",
            &hex[0..8],
            &hex[8..12],
            &hex[12..16],
            &hex[16..20],
            &hex[20..32]
        );
        text.parse().map_err(|_| CommandError::BadObjectId)
    }

    /// The start of a form: the version byte and then the domain tag as a field.
    ///
    /// # Errors
    /// [`CommandError::WrongVersion`] when the first byte is not `version`; [`CommandError::WrongDomain`] when the tag is
    /// not `domain`; and the reasons of [`text`](Self::text).
    pub fn tag(&mut self, version: u8, domain: &str) -> Result<(), CommandError> {
        if self.byte()? != version {
            return Err(CommandError::WrongVersion);
        }
        if self.text(domain.len())? != domain {
            return Err(CommandError::WrongDomain);
        }
        Ok(())
    }

    /// Check that nothing is left.
    ///
    /// # Errors
    /// [`CommandError::TrailingBytes`] when bytes remain.
    pub fn finish(&self) -> Result<(), CommandError> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(CommandError::TrailingBytes)
        }
    }
}
