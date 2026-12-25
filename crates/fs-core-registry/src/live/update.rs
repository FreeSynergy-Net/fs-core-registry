//! What an owner sends to the views of its object.
//!
//! Pattern: Value objects (no behaviour beyond order).

/// The identity of the owning host as the door client verified it on the connection (never a name the sender writes into the message).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Owner(String);

impl Owner {
    /// The owner named by its verified identity.
    #[must_use]
    pub fn new(identity: impl Into<String>) -> Self {
        Self(identity.into())
    }

    /// The identity text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The place of an update in the owner's sequence for ONE object: a snapshot names where the sequence is, every change is the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Position(pub u64);

impl Position {
    /// The position right after this one.
    #[must_use]
    pub fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

/// The revision of the object itself: it only grows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision(pub u64);

/// One message of the owner about its object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Update<T> {
    /// The whole object now; also the answer to a request for a new start. It resets a view that is behind.
    Snapshot {
        /// Where the owner's sequence is.
        position: Position,
        /// The revision of the object.
        revision: Revision,
        /// The object.
        value: T,
    },
    /// The object changed; must be exactly the next position and a higher revision.
    Change {
        /// The next position.
        position: Position,
        /// The new, higher revision.
        revision: Revision,
        /// The object after the change.
        value: T,
    },
    /// The owner deleted the object; must be exactly the next position.
    Gone {
        /// The next position.
        position: Position,
    },
}
