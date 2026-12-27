//! The two names of the start of a workflow by a command: one place, read by every reader of an act (the command line, the MCP call, the workflow act).
//!
//! Pattern: Constants - one place, so two readers never spell them twice.

/// The prefix of a parameter that is an input of the workflow: the parameter `input-title` is the input `title`.
pub const INPUT_PREFIX: &str = "input-";

/// The parameter that names the subject of the workflow (the object it acts on).
pub const SUBJECT: &str = "subject";
