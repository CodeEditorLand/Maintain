//! # Provenance::Digest::Session::Lock: poison-tolerant mutex lock for one session map

pub(in crate::Provenance::Digest::Session) fn Fn<T>(Value: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
	Value.lock().unwrap_or_else(|Each| Each.into_inner())
}
