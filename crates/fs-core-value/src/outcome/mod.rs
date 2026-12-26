//! The outcome of a decision and its parts.
//!
//! Pattern: Value Object - see [`Outcome`].

mod bytes;
mod limits;
mod pending;
mod reason;
mod value;

pub use bytes::OutcomeBytesError;
pub use limits::{OUTCOME_LIMITS, OutcomeLimits};
pub use pending::Pending;
pub use reason::Reason;
pub use value::Outcome;
