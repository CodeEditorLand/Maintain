//! # Knowledge::Channel: the wire name the emitter and the listener share
//!
//! ## What this is
//!
//! The extraction witness over `Common/Source/IPC/SkyEvent.rs`: the table that
//! expands into the event enum, read as data, with one exact pair asserted.
//!
//! ## Why it exists
//!
//! Mountain emits a variant and Sky listens for its wire string. A scanner that
//! reads literals cannot join them, because neither side writes the literal.
//! This test proves the join is derivable from the one authority both sides
//! already agree on.
//!
//! ## What it refuses
//!
//! - A copied table: the path is the Common source.
//! - A prefix assertion: the exact wire string is asserted.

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

use Maintain::Derive::Channel::Extract;

/// Read the event table and assert one pair.
#[test]
fn Table() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../Common/Configuration/Source/IPC/SkyEvent.rs");

	let Text =
		std::fs::read_to_string(&Root).expect("the event table is readable");

	let Events = Extract::Fn(&Text, "SkyEvent.rs", "DefineSkyEvents")
		.expect("the table is extracted");

	assert!(
		Events.len() > 20,
		"the table carries the whole event set, not a fragment"
	);

	assert!(
		Events.iter().any(|Each| {
			Each.Variant == "InputBoxShow"
				&& Each.Wire == "sky://input-box/show"
		}),
		"the input-box channel is derived from its variant"
	);

	assert!(
		Events.iter().any(|Each| Each.Variant == "UIShowMessageRequest"),
		"the request variants are in the same table"
	);

	let Provider = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../Mountain/Configuration/Source/Environment/UserInterfaceProvider.rs",
	);

	let Source =
		std::fs::read_to_string(&Provider).expect("the provider is readable");

	let Calls = Extract::Call(&Source, "UserInterfaceProvider.rs")
		.expect("the call sites are extracted");

	assert!(
		Calls.iter().any(|Each| {
			Each.Variant == "InputBoxShow" && Each.Function == "ShowInputBox"
		}),
		"the emitter names the variant, and the enclosing function is the \
		 owner"
	);

	let Routes = Extract::Closure(&Events, &Calls);

	assert!(
		Routes.iter().any(|Each| {
			Each.Variant == "InputBoxShow"
				&& Each.Wire == "sky://input-box/show"
				&& Each.Function == "ShowInputBox"
		}),
		"the emitter, the variant and the wire name join into one route"
	);

	let RelayPath = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../Sky/Source/Function/Sky/Bridge/InstallSimpleRelays.ts");

	let RelayText = std::fs::read_to_string(&RelayPath)
		.expect("the relay table is readable");

	let Pairs = Extract::Relay(&RelayText, "InstallSimpleRelays.ts")
		.expect("the relays are extracted");

	assert!(
		Pairs.iter().any(|Each| {
			Each.Source == "sky://input-box/show"
				&& Each.Target == "cel:input-box:show"
		}),
		"the listener side forwards the emitted channel to a DOM event"
	);
}
