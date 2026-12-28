//! # Test::Identity::Query::Support::Environment: The configuration a Cargo build script would state, as the test states it.

/// The configuration a Cargo build script would state, as the test states it.
pub(crate) fn Fn(Name:&str) -> Option<String> {

	let Value = match Name {
		"TARGET" => "aarch64-apple-darwin",

		"HOST" => "aarch64-apple-darwin",

		"PROFILE" => "release",

		"OPT_LEVEL" => "3",

		"DEBUG" => "false",

		"CARGO_CFG_PANIC" => "unwind",

		"CARGO_CFG_TARGET_FEATURE" => "aes,neon",

		_ => return None,
	};

	Some(Value.to_string())
}

use salsa::Setter;

use LibraryMaintain::{
	Identity::{Capture, Fingerprint},
	Query::{Build, Input},
};

use Store::Inventory::Query::Database;
