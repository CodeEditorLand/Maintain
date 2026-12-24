//! # LibraryMaintain::Test::Knowledge::Command: the menu group that was never a command
//!
//! ## Contract
//!
//! - `Extract::Fn::Fn(<Text>, "windowActions.ts")`: reads
//!   `workbench.action.toggleConfirmBeforeClose` as a `Command` registration
//!   and a `MenubarFileMenu` contribution with group `z_ConfirmClose`.
//! - `MUST` keep group and command apart: no contribution's command equals
//!   `z_ConfirmClose`.
//!
//! ## Limits
//!
//! - Reads the pinned Editor module only; it does not test other action files.
//! - Asserts one registration and one menu contribution, not the full
//!   catalogue.
//!
//! Because: the menu entry's `group` precedes `command.id`, so taking the
//! first string literal would report the group as a command.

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

use std::path::PathBuf;

use LibraryMaintain::Derive::Command::Extract;

/// Read the pinned actions module and assert the two relationships.
#[test]
fn Registration() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/workbench/\
		 browser/actions/windowActions.ts",
	);

	let Text =
		std::fs::read_to_string(&Root).expect("the pinned module is readable");

	let Found = Extract::Fn::Fn(&Text, "windowActions.ts")
		.expect("the module is extracted");

	let Command = "workbench.action.toggleConfirmBeforeClose";

	assert!(
		Found
			.Registration
			.iter()
			.any(|Each| Each.Kind == "Command" && Each.Command == Command),
		"the registration is read as a command"
	);

	assert!(
		Found.Contribution.iter().any(|Each| {
			Each.Menu == "MenubarFileMenu"
				&& Each.Command == Command
				&& Each.Group.as_deref() == Some("z_ConfirmClose")
		}),
		"the menu contribution keeps its group and its command apart"
	);

	assert!(
		Found.Contribution.iter().all(|Each| Each.Command != "z_ConfirmClose"),
		"a group name is never read as a command"
	);
}
