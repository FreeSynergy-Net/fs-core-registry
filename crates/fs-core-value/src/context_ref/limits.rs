//! The limits of a context reference, as one table of data.
//!
//! Pattern: Specification table - the numbers the parser and the encoder read, named nowhere else.

/// The limits of a context reference, as data: read by the parser and the encoder, named nowhere else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextRefLimits {
    /// The longest name or field segment, in bytes (the kebab rule).
    pub segment_bytes: usize,
    /// The most segments in a field path.
    pub field_segments: usize,
    /// The longest canonical text, in bytes.
    pub text_bytes: usize,
}

/// The one table of limits of [`ContextRef`]; raised only by a later minor release.
pub const CONTEXT_REF_LIMITS: ContextRefLimits = ContextRefLimits {
    segment_bytes: 63,
    field_segments: 4,
    text_bytes: 255,
};
