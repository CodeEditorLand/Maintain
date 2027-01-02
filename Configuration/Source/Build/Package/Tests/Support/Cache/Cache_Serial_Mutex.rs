//! # Build::Package::Tests::Support::Cache::Cache_Serial_Mutex: the mutex serializing package-cache tests that share the cache root

/// Serializes package-cache tests that share the cache root and prune state.
pub(crate) static Const: std::sync::Mutex<()> = std::sync::Mutex::new(());
