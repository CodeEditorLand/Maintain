//! # Test::Knowledge::Sync::Sky::Sky_Macro_Emits: The Rust emit reader descends into macro DSL token groups.

/// Reads `Relative.rs` plus every `.rs` file under `Relative/` in sorted order
/// through the shared `TestSupport::SourceTree` trimmed reader.
///
/// Leading inner doc comments are dropped from each part so the concatenation
/// parses as one Rust module; the emit calls themselves are unchanged.
fn Read_Tree(Root: &Path, Relative: &str) -> String {
	TestSupport::SourceTree::Trimmed::Fn(Root, Relative)
}

/// The Rust emit reader descends into macro DSL token groups.
#[test]
fn Sky_Macro_Emits() {
	let Emits = SkyChannel::Extract::Emit::Rust::Fn(
		concat!(
			"fn f() {\n",
			"	effect!(run_time, {\n",
			"		let _ = handle.emit(\"sky://fixture/macro\", &payload);\n",
			"	});\n",
			"}\n",
		),
		"Fixture.rs",
		&[],
	)
	.expect("the fixture parses");

	assert_eq!(Emits.len(), 1);

	assert_eq!(Emits[0].Name, "sky://fixture/macro");

	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Track = Read_Tree(
		&Root,
		"../Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Debug",
	);

	let TrackEmits = SkyChannel::Extract::Emit::Rust::Fn(&Track, "Debug", &[])
		.expect("the track effect file parses");

	assert!(
		TrackEmits.iter().any(|Each| Each.Name == "sky://debug/dap-message"),
		"the effect! body emit is read (got {} emits)",
		TrackEmits.len()
	);
}

use std::path::{Path, PathBuf};

use ::DeriveChannel::Channel::Extract;
use ::DeriveSkyChannel::SkyChannel;
