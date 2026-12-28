//! The optional serde forms of the checked values (feature `serde`).
//!
//! Pattern: Adapter - every impl is written by hand and reads through the parser of the value, so no value can be built
//! around its checks, and no form is accepted that the parser refuses. A refusal is an error whose text is the message
//! key of the [`ValueProblem`] (`value-problem-bad-id`).

mod activity;
mod change_origin;
mod context_ref;
mod file_ref;
mod helpers;
mod measures;
mod media_type;
mod object_id;
mod outcome;
mod person_ref;
mod profile_object_name;
mod reference;
mod revision;

use helpers::{once, read_text, required};
