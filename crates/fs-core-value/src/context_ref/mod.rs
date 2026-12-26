//! The context reference of a workflow run and its parts.
//!
//! Pattern: Value Object - see [`ContextRef`].

mod bytes;
mod field_path;
mod limits;
mod reference;

pub use bytes::ContextRefBytesError;
pub use field_path::FieldPath;
pub use limits::{CONTEXT_REF_LIMITS, ContextRefLimits};
pub use reference::ContextRef;
