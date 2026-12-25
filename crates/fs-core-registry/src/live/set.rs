//! A set of live views, one per key: the door's read model of groups, grants and profiles is one view per data host and key.
//!
//! Pattern: Registry of views. A gap in one view never marks the others behind: each view has its own owner, position and revision.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, Mutex, PoisonError};

use super::update::{Owner, Update};
use super::view::{Applied, LiveView, Refusal, Seen};

/// One live view per key.
pub struct ViewSet<K, T> {
    max_silence_ms: Option<u64>,
    views: Mutex<HashMap<K, Arc<LiveView<T>>>>,
}

impl<K: Eq + Hash + Clone, T> ViewSet<K, T> {
    /// An empty set; every view made in it has the silence bound `max_silence_ms`.
    #[must_use]
    pub fn new(max_silence_ms: Option<u64>) -> Self {
        Self {
            max_silence_ms,
            views: Mutex::new(HashMap::new()),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<K, Arc<LiveView<T>>>> {
        self.views.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The view of `key` owned by `owner`: made when there is none; the same view again for the same owner.
    ///
    /// # Errors
    /// The key already belongs to another owner: an owner is fixed when the view is made and never changes.
    pub fn add(&self, key: K, owner: Owner) -> Result<Arc<LiveView<T>>, OwnerTaken> {
        let mut views = self.lock();
        if let Some(view) = views.get(&key) {
            return if view.owner() == &owner {
                Ok(Arc::clone(view))
            } else {
                Err(OwnerTaken)
            };
        }
        let view = Arc::new(LiveView::new(owner, self.max_silence_ms));
        views.insert(key, Arc::clone(&view));
        Ok(view)
    }

    /// The view of `key`, when there is one.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<Arc<LiveView<T>>> {
        self.lock().get(key).cloned()
    }

    /// One message of `from` for the view of `key`; a key nobody added has no owner, so the message changes nothing.
    pub fn apply(&self, key: &K, from: &Owner, update: Update<T>, now_ms: u64) -> Applied {
        self.get(key)
            .map_or(Applied::NotOwner, |view| view.apply(from, update, now_ms))
    }

    /// The object of `key` as its owner last said it, or why not (an unknown key reads as not yet seen).
    ///
    /// # Errors
    /// [`Refusal`] of the view of `key`.
    pub fn read(&self, key: &K, now_ms: u64) -> Result<Seen<T>, Refusal> {
        self.get(key).ok_or(Refusal::NotYetSeen)?.read(now_ms)
    }

    /// The keys whose views need a snapshot (waiting or behind), for the host to ask the owners.
    #[must_use]
    pub fn needing_snapshot(&self) -> Vec<K> {
        self.lock()
            .iter()
            .filter(|(_, v)| v.needs_snapshot())
            .map(|(k, _)| k.clone())
            .collect()
    }
}

/// The key belongs to another owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnerTaken;
