//! The shared writing and reading of fields.
//!
//! Pattern: Parser - a cursor over the bytes that takes one length-prefixed field at a time.

use std::fmt::Write;

use fs_core_value::ObjectId;

use crate::CommandError;

pub(super) fn field(out: &mut Vec<u8>, bytes: &[u8], max: usize) -> Result<(), CommandError> {
    if bytes.len() > max {
        return Err(CommandError::FieldTooLong);
    }
    let length = u32::try_from(bytes.len()).map_err(|_| CommandError::FieldTooLong)?;
    out.extend_from_slice(&length.to_be_bytes());
    out.extend_from_slice(bytes);
    Ok(())
}

/// The name fields hold at most this many bytes (a kebab word is 63).
pub(super) const NAME_MAX: usize = 63;

pub(super) struct Reader<'a>(pub(super) &'a [u8]);

impl<'a> Reader<'a> {
    pub(super) fn byte(&mut self) -> Result<u8, CommandError> {
        let (first, rest) = self.0.split_first().ok_or(CommandError::Truncated)?;
        self.0 = rest;
        Ok(*first)
    }

    pub(super) fn take(&mut self, count: usize) -> Result<&'a [u8], CommandError> {
        if self.0.len() < count {
            return Err(CommandError::Truncated);
        }
        let (taken, rest) = self.0.split_at(count);
        self.0 = rest;
        Ok(taken)
    }

    pub(super) fn field(&mut self, max: usize) -> Result<&'a [u8], CommandError> {
        let prefix = self.take(4)?;
        let length = u32::from_be_bytes([prefix[0], prefix[1], prefix[2], prefix[3]]) as usize;
        if length > max {
            return Err(CommandError::FieldTooLong);
        }
        self.take(length)
    }

    pub(super) fn text(&mut self, max: usize) -> Result<&'a str, CommandError> {
        std::str::from_utf8(self.field(max)?).map_err(|_| CommandError::NotText)
    }

    pub(super) fn object_id(&mut self) -> Result<ObjectId, CommandError> {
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

    pub(super) fn tag(&mut self, domain: &str) -> Result<(), CommandError> {
        if self.byte()? != crate::VERSION {
            return Err(CommandError::WrongVersion);
        }
        if self.text(domain.len())? != domain {
            return Err(CommandError::WrongDomain);
        }
        Ok(())
    }

    pub(super) fn finish(&self) -> Result<(), CommandError> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(CommandError::TrailingBytes)
        }
    }
}
