//! Pattern: Registry (`coding.md` section 2) - the leaf crate with the one registry type; see [`Registry`].

mod graph;
pub mod live;
mod log;
mod registry;
mod rule;

pub use graph::{Bounds, Graph, GraphRefused};
pub use live::{LiveView, ViewSet};
pub use log::{Action, Actor, DEFAULT_LOG_BOUND, LogEntry};
pub use registry::{Keyed, Refused, Registry};
pub use rule::WriteRule;
