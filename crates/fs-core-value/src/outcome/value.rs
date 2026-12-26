//! `Outcome`: the one answer of a decision.
//!
//! Pattern: Value Object - a closed set of four, checked once in [`Outcome::parse`], then read as written. It carries no
//! payload besides the optional id of a result object: a bigger result is an object the decision writes and the outcome
//! points to.

use super::{OUTCOME_LIMITS, OutcomeBytesError, Pending, Reason, bytes};
use crate::{CheckedName, ObjectId, ValueProblem};

const WORD_YES: &str = "yes";
const WORD_NO: &str = "no";
const WORD_NOTHING: &str = "nothing";
const WORD_NOT_YET: &str = "not-yet";

/// What a decision says. Four outcomes, never a fifth without a decision: `Yes` (with the object that is the result, if
/// there is one), `No` (with the reason as a code), `Nothing` (the decision has no say; it is not a `No`) and `NotYet` (the
/// decision waits for something named by a code). The text form is the only spelling: `yes`, `yes:<object id>`,
/// `no:<reason>`, `nothing`, `not-yet:<pending>`, lower case, no whitespace.
/// Outcomes have no order (no `Ord`): a `Yes` is not greater than a `No`, and no decision may be built from a maximum or minimum.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Outcome {
    /// Yes, with the optional object that is the result.
    Yes(Option<ObjectId>),
    /// No, with the reason as a code.
    No(Reason),
    /// The decision has no say.
    Nothing,
    /// Not yet: it waits for the named thing.
    NotYet(Pending),
}

impl Outcome {
    /// The outcome written as `text`, canonical form only.
    ///
    /// # Errors
    /// `Empty` for no text or a missing reason or pending word; `TooLong` over the text limit or a word limit;
    /// `UnknownOutcome` when the word before the first colon is not one of the four (so also upper case and whitespace around
    /// it); `Character` for a reason or pending word a kebab word refuses (an extra colon too), for a colon after `nothing`
    /// or for an object id that is not the hyphenated lower-case form; `BadId` for text after `yes:` that is not an object id.
    pub fn parse(text: &str) -> Result<Self, ValueProblem> {
        if text.is_empty() {
            return Err(ValueProblem::Empty);
        }
        if text.len() > OUTCOME_LIMITS.text_bytes {
            return Err(ValueProblem::TooLong);
        }
        let (word, tail) = match text.split_once(':') {
            Some((word, tail)) => (word, Some(tail)),
            None => (text, None),
        };
        match (word, tail) {
            (WORD_YES, None) => Ok(Self::Yes(None)),
            (WORD_YES, Some(id)) => Ok(Self::Yes(Some(canonical_id(id)?))),
            (WORD_NOTHING, None) => Ok(Self::Nothing),
            (WORD_NOTHING, Some(_)) => Err(ValueProblem::Character),
            (WORD_NO, tail) => Ok(Self::No(Reason::parse(tail.unwrap_or_default())?)),
            (WORD_NOT_YET, tail) => Ok(Self::NotYet(Pending::parse(tail.unwrap_or_default())?)),
            _ => Err(ValueProblem::UnknownOutcome),
        }
    }

    /// The canonical text; `parse(o.text())` is `o`.
    #[must_use]
    pub fn text(&self) -> String {
        match self {
            Self::Yes(None) => WORD_YES.to_owned(),
            Self::Yes(Some(id)) => format!("{WORD_YES}:{id}"),
            Self::No(reason) => format!("{WORD_NO}:{reason}"),
            Self::Nothing => WORD_NOTHING.to_owned(),
            Self::NotYet(pending) => format!("{WORD_NOT_YET}:{pending}"),
        }
    }

    /// The canonical bytes: a kind byte (0 yes, 1 no, 2 nothing, 3 not-yet), then for yes a presence byte and the 16 id bytes
    /// when it is 1, for no and not-yet the word as four length bytes (big-endian) and the bytes.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        bytes::encode(self)
    }

    /// The outcome of canonical `bytes`, read strictly.
    ///
    /// # Errors
    /// [`OutcomeBytesError`]: an unknown kind, a presence byte other than 0 or 1, a word over the limit, text that is not
    /// UTF-8, trailing bytes, or a field that breaks the rule of its value.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, OutcomeBytesError> {
        bytes::decode(bytes)
    }
}

/// An object id in the hyphenated lower-case form only; the other forms the id parser reads are not canonical here.
fn canonical_id(text: &str) -> Result<ObjectId, ValueProblem> {
    let id: ObjectId = text.parse()?;
    if id.to_string() == text {
        Ok(id)
    } else {
        Err(ValueProblem::Character)
    }
}

impl std::fmt::Display for Outcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text())
    }
}

impl std::str::FromStr for Outcome {
    type Err = ValueProblem;

    fn from_str(text: &str) -> Result<Self, ValueProblem> {
        Self::parse(text)
    }
}
