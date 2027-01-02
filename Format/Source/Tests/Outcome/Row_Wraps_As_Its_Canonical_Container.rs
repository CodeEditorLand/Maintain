//! # Format::Tests::Outcome::Row_Wraps_As_Its_Canonical_Container: Assert the outcome row wraps as its canonical Container row keyed by changed state.

/// Assert the outcome row wraps as the canonical `FormatFormatOutcomeRow`
/// Container row and carries the same path, pass and flags.
#[test]
fn Row_Wraps_As_Its_Canonical_Container() {
	let Target = crate::Target::Struct {
		Path: PathBuf::from("Source/Main.rs"),

		Kind: crate::Kind::FormatKindEnum::Rust,
	};

	let Changed = crate::Outcome::FormatOutcomeRow::Changed(&Target);

	let Row = Changed.As_Container();

	assert_eq!(Row.NoticeID.as_str(), "FormatFormatOutcomeRow:true");

	assert_eq!(Row.Body.Path, Target.Path);

	assert_eq!(Row.Body.Kind, Target.Kind);

	assert!(Row.Body.Changed);

	let Skipped = crate::Outcome::FormatOutcomeRow::Skipped(&Target);

	let Row = Skipped.As_Container();

	assert_eq!(Row.NoticeID.as_str(), "FormatFormatOutcomeRow:false");

	assert_eq!(Row.Body.Path, Target.Path);

	assert_eq!(Row.Body.Kind, Target.Kind);

	assert!(!Row.Body.Changed);

	assert!(Row.Body.Skipped);
}

use std::path::PathBuf;
