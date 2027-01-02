//! # Format::Tests::Outcome::Constructors_Record_Pass_File_And_State: Assert the three outcome constructors record the target and its state.

/// Assert `Changed`, `Unchanged` and `Skipped` carry the target path and pass
/// with their own changed and skipped flags.
#[test]
fn Constructors_Record_Pass_File_And_State() {
	let Target = crate::Target::Struct {
		Path: PathBuf::from("Source/Main.rs"),

		Kind: crate::Kind::FormatKindEnum::Rust,
	};

	let Changed = crate::Outcome::FormatOutcomeRow::Changed(&Target);

	assert!(Changed.Changed && !Changed.Skipped);

	assert_eq!(Changed.Kind, Target.Kind);

	assert_eq!(Changed.Path, Target.Path);

	let Unchanged = crate::Outcome::FormatOutcomeRow::Unchanged(&Target);

	assert!(!Unchanged.Changed && !Unchanged.Skipped);

	assert_eq!(Unchanged.Kind, Target.Kind);

	assert_eq!(Unchanged.Path, Target.Path);

	let Skipped = crate::Outcome::FormatOutcomeRow::Skipped(&Target);

	assert!(!Skipped.Changed && Skipped.Skipped);

	assert_eq!(Skipped.Kind, Target.Kind);

	assert_eq!(Skipped.Path, Target.Path);
}

use std::path::PathBuf;
