use std::sync::{Mutex, MutexGuard, PoisonError};

// Every value behind the service's locks is replaced by a single assignment,
// so a lock poisoned by a panic elsewhere still holds a whole value.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
