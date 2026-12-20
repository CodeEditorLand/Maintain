//! # Maintain::Test::Knowledge::Channel: the wire name the emitter and the listener share
//!
//! ## Contract
//!
//! - `Extract::Fn(<Text>, "SkyEvent.rs", "DefineSkyEvents")`: returns more than
//!   20 events, including `InputBoxShow` with wire `sky://input-box/show` and
//!   `UIShowMessageRequest`.
//! - `Extract::Call(<Source>, "UserInterfaceProvider.rs")`: finds
//!   `InputBoxShow` emitted in `ShowInputBox`.
//! - `Extract::Closure(<Events>, <Calls>)`: joins variant, wire name and
//!   enclosing function into one route.
//!
//! ## Limits
//!
//! - Reads the pinned Common and Mountain sources; it does not prove every
//!   event is covered.
//! - Asserts one exact variant/wire pair and one call pair, not the full
//!   table.
//! - Does not assert the Sky bridge relay: the SkyBridge relay table is no
//!   longer a CI/test gate (the source stays).
//!
//! Because: neither side writes the wire literal, so the join is derived from
//! the shared event table.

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

/// Assert the event table yields the input-box wire name, call site and joined
/// route.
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
}
