//! # Build::Package::Tests::Support::Cache::Cache_Serial: serialize package-cache tests that share the cache root

/// Locks the package-cache serial mutex, recovering a poisoned lock.
pub(crate) fn Fn() -> std::sync::MutexGuard<'static, ()> {
	crate::Build::Package::Tests::Support::Cache::Cache_Serial_Mutex::Const
		.lock()
		.unwrap_or_else(|Each| Each.into_inner())
}
