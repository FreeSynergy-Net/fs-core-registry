//! `BasicType`: the kinds of basic value, by number and by word.
//!
//! Pattern: Value Object - a closed enum whose number and word are the wire and file forms of a kind. The numbers and
//! words are those of the kernel schema `BasicType`; a new kind is appended at the end, never renumbered.

/// The kinds of basic type. `Unknown` is the number 0 and never a kind of a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u16)]
#[non_exhaustive]
pub enum BasicType {
    /// The kind `unknown` (number 0).
    Unknown = 0,
    /// The kind `text` (number 1).
    Text = 1,
    /// The kind `multilineText` (number 2).
    MultilineText = 2,
    /// The kind `email` (number 3).
    Email = 3,
    /// The kind `phone` (number 4).
    Phone = 4,
    /// The kind `name` (number 5).
    Name = 5,
    /// The kind `address` (number 6).
    Address = 6,
    /// The kind `place` (number 7).
    Place = 7,
    /// The kind `date` (number 8).
    Date = 8,
    /// The kind `dateTime` (number 9).
    DateTime = 9,
    /// The kind `language` (number 10).
    Language = 10,
    /// The kind `link` (number 11).
    Link = 11,
    /// The kind `image` (number 12).
    Image = 12,
    /// The kind `key` (number 13).
    Key = 13,
    /// The kind `choice` (number 14).
    Choice = 14,
    /// The kind `keywords` (number 15).
    Keywords = 15,
    /// The kind `reference` (number 16).
    Reference = 16,
    /// The kind `integer` (number 17).
    Integer = 17,
    /// The kind `duration` (number 18).
    Duration = 18,
    /// The kind `flag` (number 19).
    Flag = 19,
    /// The kind `whole` (number 20).
    Whole = 20,
    /// The kind `time` (number 21).
    Time = 21,
    /// The kind `color` (number 22).
    Color = 22,
    /// The kind `timeZone` (number 23).
    TimeZone = 23,
    /// The kind `localDateTime` (number 24).
    LocalDateTime = 24,
    /// The kind `objectId` (number 25).
    ObjectId = 25,
    /// The kind `inlineText` (number 26).
    InlineText = 26,
    /// The kind `measure` (number 27).
    Measure = 27,
    /// The kind `mediaType` (number 28).
    MediaType = 28,
    /// The kind `gtin` (number 29).
    Gtin = 29,
    /// The kind `secret` (number 30).
    Secret = 30,
    /// The kind `line` (number 31).
    Line = 31,
    /// The kind `prose` (number 32).
    Prose = 32,
}

impl BasicType {
    /// Every kind this version knows, in the order of the numbers, without `Unknown`.
    pub const ALL: &'static [Self] = &[
        Self::Text,
        Self::MultilineText,
        Self::Email,
        Self::Phone,
        Self::Name,
        Self::Address,
        Self::Place,
        Self::Date,
        Self::DateTime,
        Self::Language,
        Self::Link,
        Self::Image,
        Self::Key,
        Self::Choice,
        Self::Keywords,
        Self::Reference,
        Self::Integer,
        Self::Duration,
        Self::Flag,
        Self::Whole,
        Self::Time,
        Self::Color,
        Self::TimeZone,
        Self::LocalDateTime,
        Self::ObjectId,
        Self::InlineText,
        Self::Measure,
        Self::MediaType,
        Self::Gtin,
        Self::Secret,
        Self::Line,
        Self::Prose,
    ];

    /// The number, for the wire.
    #[must_use]
    pub const fn number(self) -> u16 {
        self as u16
    }

    /// The kind of a number; `None` for a number no kind has.
    #[must_use]
    pub fn from_number(number: u16) -> Option<Self> {
        if number == 0 {
            return Some(Self::Unknown);
        }
        Self::ALL
            .iter()
            .copied()
            .find(|kind| kind.number() == number)
    }

    /// The word (`multilineText`); `unknown` for `Unknown`. Edge only (wire, file).
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Text => "text",
            Self::MultilineText => "multilineText",
            Self::Email => "email",
            Self::Phone => "phone",
            Self::Name => "name",
            Self::Address => "address",
            Self::Place => "place",
            Self::Date => "date",
            Self::DateTime => "dateTime",
            Self::Language => "language",
            Self::Link => "link",
            Self::Image => "image",
            Self::Key => "key",
            Self::Choice => "choice",
            Self::Keywords => "keywords",
            Self::Reference => "reference",
            Self::Integer => "integer",
            Self::Duration => "duration",
            Self::Flag => "flag",
            Self::Whole => "whole",
            Self::Time => "time",
            Self::Color => "color",
            Self::TimeZone => "timeZone",
            Self::LocalDateTime => "localDateTime",
            Self::ObjectId => "objectId",
            Self::InlineText => "inlineText",
            Self::Measure => "measure",
            Self::MediaType => "mediaType",
            Self::Gtin => "gtin",
            Self::Secret => "secret",
            Self::Line => "line",
            Self::Prose => "prose",
        }
    }

    /// The kind of a word, the reverse of [`Self::word`]; `None` for `unknown` and every other word.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.word() == word)
    }
}
