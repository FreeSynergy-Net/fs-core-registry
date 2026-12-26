//! The value of a parameter: a text, or a checked list of texts.
//!
//! Pattern: Value Object with a Builder - `ParamList::new` is the only way to a list and holds every bound, so a
//! `Param::List` can only exist checked.

use crate::{CommandError, LIMITS};

/// The kind byte of a text parameter in the canonical bytes.
pub(crate) const KIND_TEXT: u8 = 0;

/// The kind byte of a list parameter in the canonical bytes.
pub(crate) const KIND_LIST: u8 = 1;

/// An ordered list of non-empty texts. The order is kept as written, duplicates are allowed, and the empty list is
/// allowed and differs from a parameter that is not given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamList(Vec<String>);

impl ParamList {
    /// A list of `items`, in the order given.
    ///
    /// # Errors
    /// `TooManyListItems` (over 256), `ListItemEmpty` (an empty item), `NotText` (an item holds a NUL),
    /// `ListItemTooLong` (an item over 256 bytes), `ListTooLong` (the items together over 16 KiB).
    pub fn new(items: Vec<String>) -> Result<Self, CommandError> {
        if items.len() > LIMITS.list_items {
            return Err(CommandError::TooManyListItems);
        }
        let mut total: usize = 0;
        for item in &items {
            if item.is_empty() {
                return Err(CommandError::ListItemEmpty);
            }
            if item.contains('\0') {
                return Err(CommandError::NotText);
            }
            if item.len() > LIMITS.item_bytes {
                return Err(CommandError::ListItemTooLong);
            }
            total += item.len();
            if total > LIMITS.list_bytes {
                return Err(CommandError::ListTooLong);
            }
        }
        Ok(Self(items))
    }

    /// The items, in the order given.
    #[must_use]
    pub fn items(&self) -> &[String] {
        &self.0
    }

    /// How many items the list holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether the list holds no item.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// The value of one parameter: a closed choice of two shapes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Param {
    /// A text, at most 1 KiB.
    Text(String),
    /// A checked list of texts.
    List(ParamList),
}
