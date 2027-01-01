//! # Test::Export::Support::Environment: Restores one process environment variable when dropped.

/// Restores one process environment variable when dropped.
pub(crate) struct SupportEnvironment {
	Key: String,

	Previous: Option<std::ffi::OsString>,
}

#[path = "Environment/ImplDrop.rs"]
pub mod ImplDrop;

#[path = "Environment/Set.rs"]
pub mod Set;

#[path = "Environment/Unset.rs"]
pub mod Unset;
