//! # Knowledge::Command: the menu group that was never a command
//!
//! ## What this is
//!
//! The extraction witness over the pinned `windowActions.ts`: one registration,
//! one menu contribution, and the assertion that the group name is not a
//! command.
//!
//! ## Why it exists
//!
//! The existing catalogue takes the first string literal in the argument list.
//! In this file the menu entry's `group` precedes its `command.id`, so that
//! rule reports `z_ConfirmClose` as a command. Reading the object by property
//! name is the fix, and this test is the counterexample the research cited.
//!
//! ## What it refuses
//!
//! - A fixture: the path is the pinned Editor source.
//! - A shape-only assertion: the exact command identity is asserted, and the
//!   group name is asserted absent from every contribution's command.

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

use Maintain::Derive::Command::Extract;

/// Read the pinned actions module and assert the two relationships.
#[test]
fn Registration() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/workbench/\
		 browser/actions/windowActions.ts",
	);

	let Text =
		std::fs::read_to_string(&Root).expect("the pinned module is readable");

	let Found = Extract::Fn(&Text, "windowActions.ts")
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
