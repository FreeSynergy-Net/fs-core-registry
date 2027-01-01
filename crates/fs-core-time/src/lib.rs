//! `fs-core-time`: the time facts of the core: the instant [`Utc`], the calendar values [`Date`], [`WallTime`], [`Zone`] and [`Span`], and
//! the boot-time facts [`BootId`], [`Ticks`] and the port [`TicksSource`].
//!
//! An instant is stored as UTC milliseconds since the epoch and compared and sorted as a number. The canonical text is
//! `YYYY-MM-DDTHH:MM:SS.mmmZ` for the years 0 to 9999. [`Utc::parse`] reads back exactly the canonical text (and the whole-second text of an older list); reading an RFC 3339 text with an offset is a job of the
//! formats, not of this value. The port [`Clock`] says what time it is now. A [`Date`] is a calendar day and a [`WallTime`] is a local date and time; both count days or seconds since 1970-01-01 without a zone, a [`Weekday`] is a day of the week (`Date::weekday`, `WallTime::weekday`), a [`Zone`] is only the checked name of
//! an IANA zone and a [`Span`] is nominal days plus exact seconds; none of them turns a wall time into an instant, because
//! that needs the rules of a zone, which belong to a port of the host. Layer 0: no dependency, std only.
//!
//! Pattern: Value object (also `Weekday`); the calendar arithmetic is one private module shared by `Date`, `WallTime` and `Utc`.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod boot;
mod civil;
mod clock;
mod date;
mod problem;
mod span;
mod utc;
mod wall_time;
mod weekday;
mod zone;

pub use boot::{BOOT_ID_MAX, BootId, BootIdProblem, Ticks, TicksSource};
pub use clock::Clock;
pub use date::Date;
pub use problem::TimeProblem;
pub use span::{SPAN_LIMITS, Span, SpanLimits};
pub use utc::Utc;
pub use wall_time::WallTime;
pub use weekday::Weekday;
pub use zone::{ZONE_LIMITS, Zone, ZoneLimits};
