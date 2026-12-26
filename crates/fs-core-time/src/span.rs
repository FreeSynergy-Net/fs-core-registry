//! `Span`: a JSCalendar duration, nominal days plus exact seconds. `Span::parse` reads ONE canonical spelling only, a subset of the
//! JSCalendar duration: a calendar format that reads foreign durations (`PT90S`, `P1W`, `PT1H0M`, fractions) normalises them itself
//! and builds the value with `Span::new` (a lossy case is that format's loss entry).
//!
//! Pattern: Value object. Days and seconds are never merged: a day is not 86400 seconds here, because a day across a
//! daylight saving change is longer or shorter.

use std::fmt::{self, Write};

use crate::problem::TimeProblem;

/// The limits of a span, as data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpanLimits {
    /// The most nominal days.
    pub days: u32,
    /// The most exact seconds.
    pub seconds: u64,
}

/// The one table of the limits of a [`Span`].
pub const SPAN_LIMITS: SpanLimits = SpanLimits {
    days: 36_500,
    seconds: 4_294_967_295,
};

/// A duration of nominal days plus exact seconds. The canonical text has one spelling: `P`, the days as `<n>D` when there
/// are any, then `T` and the hours, minutes and seconds as `<n>H`, `<n>M`, `<n>S` when each is above 0; the zero span is
/// `PT0S`. Ordered by days, then seconds: a STORAGE order of the fields only, not of the length of time (`P1D` sorts below `PT90000S`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Span {
    days: u32,
    seconds: u64,
}

impl Span {
    /// A span of `days` nominal days and `seconds` exact seconds.
    ///
    /// # Errors
    /// [`TimeProblem::OutOfRange`] when a number is over [`SPAN_LIMITS`].
    pub fn new(days: u32, seconds: u64) -> Result<Self, TimeProblem> {
        if days > SPAN_LIMITS.days || seconds > SPAN_LIMITS.seconds {
            return Err(TimeProblem::OutOfRange);
        }
        Ok(Self { days, seconds })
    }

    /// Read the canonical text and nothing else (no weeks, no fraction, no sign, no other order or spelling).
    ///
    /// # Errors
    /// [`TimeProblem`]: `Empty`, `Character` (any other shape or spelling) or `OutOfRange` (a number over its limit).
    pub fn parse(text: &str) -> Result<Self, TimeProblem> {
        if text.is_empty() {
            return Err(TimeProblem::Empty);
        }
        let mut rest = text.strip_prefix('P').ok_or(TimeProblem::Character)?;
        let mut days = 0_u64;
        let mut seconds = 0_u64;
        let mut in_time = false;
        let mut last_unit = b' ';
        while !rest.is_empty() {
            if let Some(after) = rest.strip_prefix('T') {
                if in_time {
                    return Err(TimeProblem::Character);
                }
                in_time = true;
                rest = after;
                continue;
            }
            let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
            let unit = *rest.as_bytes().get(digits).ok_or(TimeProblem::Character)?;
            let number = parse_number(&rest[..digits])?;
            let allowed = if in_time {
                unit_rank(unit) > unit_rank(last_unit)
            } else {
                unit == b'D' && last_unit == b' '
            };
            if !allowed {
                return Err(TimeProblem::Character);
            }
            match unit {
                b'D' => days = number,
                b'H' => seconds = number.checked_mul(3600).ok_or(TimeProblem::OutOfRange)?,
                b'M' => seconds = seconds.saturating_add(number.saturating_mul(60)),
                _ => seconds = seconds.saturating_add(number),
            }
            last_unit = unit;
            rest = &rest[digits + 1..];
        }
        let days = u32::try_from(days).map_err(|_| TimeProblem::OutOfRange)?;
        let span = Self::new(days, seconds)?;
        if span.text() == text {
            Ok(span)
        } else {
            Err(TimeProblem::Character)
        }
    }

    /// The canonical text.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = String::from("P");
        if self.days > 0 {
            let _ = write!(out, "{}D", self.days);
        }
        if self.seconds > 0 || self.days == 0 {
            out.push('T');
            let (hours, minutes, seconds) = (
                self.seconds / 3600,
                self.seconds % 3600 / 60,
                self.seconds % 60,
            );
            if hours > 0 {
                let _ = write!(out, "{hours}H");
            }
            if minutes > 0 {
                let _ = write!(out, "{minutes}M");
            }
            if seconds > 0 || self.seconds == 0 {
                let _ = write!(out, "{seconds}S");
            }
        }
        out
    }

    /// The nominal days.
    #[must_use]
    pub const fn days(&self) -> u32 {
        self.days
    }

    /// The exact seconds.
    #[must_use]
    pub const fn seconds(&self) -> u64 {
        self.seconds
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text())
    }
}

/// A run of ASCII digits as a number; no digits is a bad shape, a number over `u64` is out of range.
fn parse_number(digits: &str) -> Result<u64, TimeProblem> {
    if digits.is_empty() {
        return Err(TimeProblem::Character);
    }
    digits
        .bytes()
        .try_fold(0_u64, |sum, b| {
            sum.checked_mul(10)
                .and_then(|n| n.checked_add(u64::from(b - b'0')))
        })
        .ok_or(TimeProblem::OutOfRange)
}

/// The place of a time unit in the canonical order (hours, minutes, seconds); 0 for anything else.
const fn unit_rank(unit: u8) -> u8 {
    match unit {
        b'H' => 1,
        b'M' => 2,
        b'S' => 3,
        _ => 0,
    }
}
