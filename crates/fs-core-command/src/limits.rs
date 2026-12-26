//! The one table of numbers every part of a command is held to.
//!
//! Pattern: Value Object - one const table that building, writing and reading all read; no other place names a number.

/// Every bound of a command, in bytes unless the name says otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The most parameters a command holds.
    pub params: usize,
    /// The longest text value of a parameter.
    pub text_bytes: usize,
    /// The longest canonical target text.
    pub target_text_bytes: usize,
    /// The most items a list holds.
    pub list_items: usize,
    /// The longest item of a list.
    pub item_bytes: usize,
    /// The most bytes all items of one list hold together (the sum of the item lengths).
    pub list_bytes: usize,
    /// The longest whole canonical command.
    pub command_bytes: usize,
}

/// The bounds of a command. A bound is raised by a change of this table in a later minor release, never by a notation.
pub const LIMITS: Limits = Limits {
    params: 32,
    text_bytes: 1024,
    target_text_bytes: 2048,
    list_items: 256,
    item_bytes: 256,
    list_bytes: 16384,
    command_bytes: 65536,
};

/// The longest whole canonical command, in bytes. The connector frame and the door request are bounded by this one
/// number: they import it and never name their own.
pub const MAX_COMMAND_BYTES: usize = LIMITS.command_bytes;
