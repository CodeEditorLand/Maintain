//! # Build::Package::Tests::Support::Cache::Cache_Serial: serialize package-cache tests that share the cache root

/// Serializes package-cache tests through the shared `TestSupport::Serial`
/// mutex, recovering a poisoned lock.
pub(crate) fn Fn() -> std::sync::MutexGuard<'static, ()> {
	TestSupport::Serial::Fn()
}
