//! `Quantity`: an amount and the unit it is counted in (`250 GRM`). Parse, write and equal, nothing more.
//!
//! Pattern: Value Object - the pair of [`Amount`] and [`UnitRef`]. Converting between units, comparing across units and adding
//! are not here: they need the unit catalog, and live in the converter crate. Money is not a quantity.

use std::fmt;
use std::str::FromStr;

use crate::{Amount, UnitRef, ValueProblem};

/// An amount in a unit: `500 GRM`, `2 C62`. Two quantities are equal when the amounts are equal numbers and the units are the same
/// code (`500 GRM` is not `0.5 KGM` here: that is a conversion).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Quantity {
    amount: Amount,
    unit: UnitRef,
}

impl Quantity {
    /// The quantity of an amount in a unit.
    #[must_use]
    pub const fn new(amount: Amount, unit: UnitRef) -> Self {
        Self { amount, unit }
    }

    /// The quantity written as `<amount> <unit>`: one space between, nothing before or after.
    ///
    /// # Errors
    /// `Empty` for no text, `Character` when the text is not two parts split by exactly one space, otherwise the refusal of
    /// [`Amount::parse`] or of [`UnitRef::parse`].
    pub fn parse(text: &str) -> Result<Self, ValueProblem> {
        if text.is_empty() {
            return Err(ValueProblem::Empty);
        }
        let (amount, unit) = text.split_once(' ').ok_or(ValueProblem::Character)?;
        Ok(Self {
            amount: Amount::parse(amount)?,
            unit: UnitRef::parse(unit)?,
        })
    }

    /// The amount.
    #[must_use]
    pub const fn amount(&self) -> Amount {
        self.amount
    }

    /// The unit.
    #[must_use]
    pub const fn unit(&self) -> &UnitRef {
        &self.unit
    }
}

impl fmt::Display for Quantity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.unit)
    }
}

impl FromStr for Quantity {
    type Err = ValueProblem;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text)
    }
}
