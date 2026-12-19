//! # Knowledge::Track: the dispatcher read as data
//!
//! ## What this is
//!
//! The extraction witness: Mountain's real dispatcher and its domain modules
//! are parsed, the `Try!` order is asserted, one domain's predicate and
//! operations are compared, and the known discrepancies are counted.
//!
//! ## Why it exists
//!
//! A fixture would prove the parser parses the fixture. Reading the dispatcher
//! that runs proves the extraction agrees with the source the product executes,
//! and a domain added or reordered fails here rather than in a generated table.
//!
//! ## What it refuses
//!
//! - A copied fixture: the path is the Mountain tree.
//! - A count without names: the order is asserted by name, not by length alone.
//! - A repair: the discrepancies are counted, not fixed.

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

use Maintain::Derive::Track::{Extract, Project::Predicate};

/// Read the real dispatcher and assert what it states.
#[test]
fn Dispatcher() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
	);

	let Domains = Extract::Fn(&Root).expect("the dispatcher is extracted");

	assert_eq!(Domains.len(), 27, "the dispatcher tries 27 domains");

	assert_eq!(Domains[0].Name, "Shim");

	assert_eq!(Domains[1].Name, "FileSystem");

	assert_eq!(Domains[15].Name, "UserInterface");

	assert_eq!(Domains[16].Name, "WindowUI");

	let Keybinding = Domains
		.iter()
		.find(|Each| Each.Name == "Keybinding")
		.expect("Keybinding is a domain");

	assert!(Keybinding.Predicate.contains(&Predicate::Enum::Exact(
		"Keybinding.GetResolved".to_string()
	)));

	assert!(
		Keybinding.Operation.contains(&"Keybinding.GetResolved".to_string())
	);

	let FileWatcher = Domains
		.iter()
		.find(|Each| Each.Name == "FileWatcher")
		.expect("FileWatcher is a domain");

	assert_eq!(FileWatcher.Operation.len(), 2, "two arms are implemented");

	let Selections = Extract::Compare(&Domains);

	let Watcher = Selections
		.iter()
		.find(|Each| Each.Domain == "FileWatcher")
		.expect("FileWatcher has a selection");

	assert_eq!(
		Watcher.Unimplemented.len(),
		3,
		"Watch, Unwatch and WatchStatus are claimed but unimplemented"
	);
}
