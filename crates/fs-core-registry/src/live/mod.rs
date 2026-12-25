//! The LIVE VIEW of an owner's object: a part that needs another owner's object holds a view of it, never a copy.
//!
//! Pattern: State + Observer. The view is fed by the owner's positioned updates, refuses a read while it is behind, and tells its
//! subscribers when it changes. The transport, the door client and the clock are NOT here: the caller hands in the sender it already
//! verified and the monotonic milliseconds it already read.

mod set;
mod step;
mod update;
mod view;

pub use set::{OwnerTaken, ViewSet};
pub use update::{Owner, Position, Revision, Update};
pub use view::{Applied, LiveView, Refusal, Seen, ViewEvent, ViewEventKind};
