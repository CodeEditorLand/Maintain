//! # LibraryMaintain::Test::Knowledge::Track: the dispatcher read as data
//!
//! ## Contract
//!
//! - `Extract::Fn(<Root>)`: returns 27 domains in dispatcher order, with `Shim`
//!   first, `FileSystem` second, `UserInterface` at index 15, `WindowUI` at
//!   index 16, `Authentication` at index 25 and `MainThread` at index 26.
//! - `MUST` record `Keybinding.GetResolved` as the operation of `Keybinding`
//!   (its predicate is the generated claims table, classified `Other`), and
//!   seven operations for `FileWatcher`.
//! - `Extract::Compare(<Domains>)`: reports no literal `Unimplemented` claim
//!   for `FileWatcher` (the claims table hides the predicate) and seven
//!   `Unclaimed` operations.
//!
//! ## Limits
//!
//! - Reads the pinned Mountain dispatcher and its domain modules; counts known
//!   discrepancies rather than fixing them.
//!
//! Because: reading the dispatcher that runs proves the extraction agrees with
//! the source the product executes.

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

/// Read the real dispatcher and assert what it states.
#[test]
fn Dispatcher() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
	);

	let Domains = Extract::Fn::Fn(&Root).expect("the dispatcher is extracted");

	assert_eq!(Domains.len(), 27, "the dispatcher tries 27 domains");

	assert_eq!(Domains[0].Name, "Shim");

	assert_eq!(Domains[1].Name, "FileSystem");

	assert_eq!(Domains[15].Name, "UserInterface");

	assert_eq!(Domains[16].Name, "WindowUI");

	assert_eq!(Domains[25].Name, "Authentication");

	assert_eq!(Domains[26].Name, "MainThread");

	let Keybinding = Domains
		.iter()
		.find(|Each| Each.Name == "Keybinding")
		.expect("Keybinding is a domain");

	assert!(
		!Keybinding
			.Predicate
			.iter()
			.any(|Each| matches!(Each, Predicate::ProjectPredicateEnum::Exact(_))),
		"the claims table is not a literal Exact predicate"
	);

	assert!(
		Keybinding
			.Predicate
			.iter()
			.any(|Each| matches!(Each, Predicate::ProjectPredicateEnum::Other(_))),
		"the claims-table lookup is classified as Other"
	);

	assert!(
		Keybinding.Operation.contains(&"Keybinding.GetResolved".to_string())
	);

	assert_eq!(
		Domains
			.iter()
			.find(|Each| Each.Name == "FileWatcher")
			.expect("FileWatcher is a domain")
			.Operation
			.len(),
		7,
		"seven arms are implemented"
	);

	let FileWatcher = Extract::Compare::Fn(&Domains)
		.into_iter()
		.find(|Each| Each.Domain == "FileWatcher")
		.expect("FileWatcher has a selection");

	assert_eq!(
		FileWatcher.Unimplemented.len(),
		0,
		"the claims table hides the predicate"
	);

	assert_eq!(
		FileWatcher.Unclaimed.len(),
		7,
		"every implemented FileWatcher operation is unclaimed through the \
		 claims table"
	);
}

use std::path::PathBuf;

use DeriveTrack::Track::{Extract, Project::Predicate};
