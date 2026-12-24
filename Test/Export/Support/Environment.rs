//! # Test::Export::Support::Environment: Restores one process environment variable when dropped.

/// Restores one process environment variable when dropped.
pub(crate) struct Struct {
	Key:String,

	Previous:Option<std::ffi::OsString>,
}

pub mod ImplDrop;

pub mod Set;

pub mod Unset;
