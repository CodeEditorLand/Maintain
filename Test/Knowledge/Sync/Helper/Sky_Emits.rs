//! # Test::Knowledge::Sync::Helper::Sky_Emits: The Rust emit reader finds a `sky://` call site in the pinned dispatch file.

/// The Rust emit reader finds a `sky://` call site in the pinned dispatch file.
#[test]
fn Fn() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Dispatch = std::fs::read_to_string(Root.join(
		"../Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs",
	))
	.expect("the dispatch file is readable");

	let Emits =
		SkyChannel::Extract::Emit::Rust::Fn(&Dispatch, "DispatchMatch.rs", &[])
			.expect("the dispatch file parses");

	assert!(
		Emits.iter().any(|Each| Each.Name == "sky://storage/changed"),
		"the storage change emit is read from its call site (got {} emits)",
		Emits.len()
	);
}

use std::path::PathBuf;

use ::DeriveChannel::{Channel::{Extract, Extract::RouteTable}, Stub};
use ::DeriveHandler::{Handler};
use ::DeriveSkyChannel::{SkyChannel};
use ::Derive::{Define};
