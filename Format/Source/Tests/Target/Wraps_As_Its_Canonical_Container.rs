//! # Format::Tests::Target::Wraps_As_Its_Canonical_Container: Assert one file and its pass wrap as the canonical FormatTarget Container row.

/// Assert the target row wraps as the canonical `FormatTarget` Container row
/// with the same path and pass.
#[test]
fn Wraps_As_Its_Canonical_Container() {
	let Target = crate::Target::Struct {
		Path: PathBuf::from("Source/Main.rs"),
		Kind: crate::Kind::FormatKindEnum::Rust,
	};

	let Row = Target.As_Container();

	assert_eq!(Row.NoticeID.as_str(), "FormatTarget");

	assert_eq!(Row.Body.Path, Target.Path);

	assert_eq!(Row.Body.Kind, Target.Kind);
}

use std::path::PathBuf;
