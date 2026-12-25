//! `FileRef`: a file with its checksum.
//!
//! Pattern: Value Object - three parts that are each already a checked value; the fields stay public because no part may
//! contradict another.

use crate::{MediaType, Reference};

/// A file in the file store with its checksum.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FileRef {
    /// Where the file is.
    pub iri: Reference,
    /// SHA-256 of its bytes.
    pub sha256: [u8; 32],
    /// What it is.
    pub media_type: MediaType,
}
