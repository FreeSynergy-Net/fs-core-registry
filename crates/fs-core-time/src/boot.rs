//! `BootId`, `Ticks` and `TicksSource`: the boot-time facts a stamp and the host clock count on.
//!
//! Pattern: Value Object - `BootId` is one clean line that names a boot; `Ticks` is the time since that boot (suspend
//! included), which never goes back inside one boot and does not depend on the wall clock. Neither reads the machine:
//! the host that owns the counter does. `TicksSource` is the port the host implements (Port).

use std::fmt;
use std::time::Duration;

/// The longest boot id, in bytes (the id is ASCII).
pub const BOOT_ID_MAX: usize = 64;

/// Why a text is not a boot id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BootIdProblem {
    /// The text is empty.
    Empty,
    /// The text is longer than [`BOOT_ID_MAX`].
    TooLong,
    /// The text holds a character outside `[0-9a-zA-Z-]`.
    Character,
}

impl fmt::Display for BootIdProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "boot id is empty",
            Self::TooLong => "boot id is too long",
            Self::Character => "boot id holds a character outside 0-9, a-z, A-Z and -",
        })
    }
}

impl std::error::Error for BootIdProblem {}

/// Pattern: Value Object - the id of one boot: 1 to [`BOOT_ID_MAX`] characters of `[0-9a-zA-Z-]`. A stamp carries it, so
/// it dies at a reboot. Case counts.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BootId(String);

impl BootId {
    /// Read a boot id from a text.
    ///
    /// # Errors
    /// [`BootIdProblem`] when the text is empty, longer than [`BOOT_ID_MAX`] or holds another character.
    pub fn parse(text: &str) -> Result<Self, BootIdProblem> {
        if text.is_empty() {
            return Err(BootIdProblem::Empty);
        }
        if text.len() > BOOT_ID_MAX {
            return Err(BootIdProblem::TooLong);
        }
        if !text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err(BootIdProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    /// The text of the id.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for BootId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Value Object - the time since boot, suspend included. Boot time, not wall time: compare two `Ticks` only
/// under one [`BootId`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ticks(Duration);

impl Ticks {
    /// The ticks of a time since boot.
    #[must_use]
    pub const fn since_boot(elapsed: Duration) -> Self {
        Self(elapsed)
    }

    /// The time since boot.
    #[must_use]
    pub const fn elapsed(self) -> Duration {
        self.0
    }

    /// These ticks moved on by `by`; `None` when the number does not fit.
    #[must_use]
    pub fn checked_add(self, by: Duration) -> Option<Self> {
        self.0.checked_add(by).map(Self)
    }
}

/// The boot-time counter a part counts its deadlines on, and the id of the boot it belongs to (on Linux `CLOCK_BOOTTIME`,
/// which counts suspend; never an `Instant`, never wall time). The layer that knows the machine implements it; tests hand
/// in a fake. A family without such a counter answers `None`, and every caller then fails closed.
///
/// There is one method on purpose: the boot id and the ticks come from ONE look at the machine, so a reboot can never
/// pair the id of one boot with the ticks of another, and no implementation can answer the two apart.
pub trait TicksSource: Send + Sync {
    /// The id of the boot and the time since that boot, read together; `None` when this family has no such counter or
    /// the machine could not give one consistent look.
    fn read(&self) -> Option<(BootId, Ticks)>;
}
