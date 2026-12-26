//! # LibraryMaintain::Test::Knowledge::Diff: the four backends upstream already selects between
//!
//! ## Contract
//!
//! - `Extract::Derive::Fn::Fn(<Text>, "linesDiffComputers.ts")`: returns
//!   `getLegacy`, `getDefault`, `getAdvancedExternal`, `getAdvancedWasm` in
//!   source order, each with expression `Arrow`.
//! - `Extract::Derive::Receipt::Fn(<Text>, "linesDiffComputers.ts")`: counts 4
//!   candidates, 4 recognized and 0 unsupported.
//!
//! ## Limits
//!
//! - Proves selection exists, not that any backend is correct.
//! - Reads the pinned upstream module only.
//!
//! Because: a fixture naming all four from the real file is evidence; a count
//! alone would pass on any object with four keys.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

/// The factory exposes exactly these four selectors.
#[test]
fn ReadsSelectableBackends() {
	let Path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/editor/common/\
		 diff/linesDiffComputers.ts",
	);

	let Text = std::fs::read_to_string(&Path).expect("the factory is readable");

	let Records = Extract::Derive::Fn::Fn(&Text, "linesDiffComputers.ts")
		.expect("the factory is extracted");

	let Names:Vec<&str> =
		Records.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(
		Names,
		vec![
			"getLegacy",
			"getDefault",
			"getAdvancedExternal",
			"getAdvancedWasm"
		],

		"the factory names four selectable realizations, in source order"
	);

	assert!(
		Records.iter().all(|Each| Each.Expression == "Arrow"),

		"every member is a thunk, so selection is deferred to the caller"
	);

	let Receipt = Extract::Derive::Receipt::Fn(&Text, "linesDiffComputers.ts")
		.expect("the pass is counted");

	assert_eq!(
		Receipt.Candidate, 4,

		"coverage is counted at the member level: four members exist"
	);

	assert_eq!(Receipt.Recognized, 4, "all four members are read");

	assert_eq!(
		Receipt.Unsupported, 0,

		"a member-level count with every member read leaves no gap"
	);
}

use std::path::PathBuf;

use LibraryMaintain::Derive::Diff::Extract;
