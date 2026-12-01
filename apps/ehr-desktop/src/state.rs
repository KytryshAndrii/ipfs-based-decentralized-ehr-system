//! Access to the state shared by the window callbacks.
use crate::models::{Session, State, View};
use ehr_core::IndexEntry;
use std::sync::{Arc, Mutex, MutexGuard};

/// The guarded values have no invariants a panic could break, so a poisoned lock is still usable.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl State {
    pub(crate) fn session(&self) -> Option<Arc<Session>> {
        lock(&self.session).clone()
    }

    /// Replaces the session (login, logout) and returns the previous one.
    pub(crate) fn set_session(&self, session: Option<Arc<Session>>) -> Option<Arc<Session>> {
        std::mem::replace(&mut *lock(&self.session), session)
    }

    pub(crate) fn view(&self) -> MutexGuard<'_, View> {
        lock(&self.view)
    }

    pub(crate) fn doc_at(&self, index: i32) -> Option<IndexEntry> {
        usize::try_from(index)
            .ok()
            .and_then(|index| self.view().docs.get(index).cloned())
    }
}
