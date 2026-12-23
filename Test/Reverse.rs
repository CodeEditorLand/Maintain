//! # LibraryMaintain::Test::Reverse: the reverse registry derives from facts and senders
//!
//! ## Contract
//!
//! - `Route_Facts_Derive`: calls `Derive::Reverse::Fn` on the repository root
//!   and asserts the derived table is 688 rows (347 notifications, 341
//!   requests) over 684 distinct keys, with every `Key`, `Shape`, `Proxy`,
//!   `Family`, `HandlerId` (`Reverse.ts#<Key>`) and `Source` family populated.
//! - `Route_Facts_Are_Not_Parsed_From_Policy`: the policy parser ignores the
//!   generated `RouteFacts` section (a copy with an empty array still parses
//!   the authored policy), and two derivations return identical rows.
//! - `Policy_Section_Matches_Derived_Rows`: `Codegen::Reverse::RenderPolicy`
//!   reproduces the committed `RouteFacts` section byte for byte from the
//!   derived rows, so the generated policy section and `ReverseRoutes.ts` are
//!   one projection.
//! - `MUST` fail loudly when the policy, Rest facts or Mountain source cannot
//!   be read; no silent skip.
//!
//! ## Limits
//!
//! - Reads source and generated facts at test time; does not execute a route
//!   handler or run the TypeScript parity test (that stays in
//!   `Element/Cocoon/Test/Protocol/ReverseRoutes.test.ts`).
//! - The policy-without-RouteFacts probe mutates an in-memory copy only; the
//!   committed policy is never modified.
//!
//! Because: the parity test proves the derived metadata equals the live hand
//! tables, and this test proves the derivation no longer reads its own output.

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

use std::collections::BTreeSet;

use std::path::{Path, PathBuf};

use LibraryMaintain::Codegen::Reverse as ReverseCodegen;

use LibraryMaintain::Derive::Reverse;

/// The repository root (the Maintain package is `Element/Maintain`).
fn Root() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("..")
		.join("..")
}

/// Read one file, failing loudly when it is absent.
fn Read(Path:&Path) -> String {
	std::fs::read_to_string(Path).unwrap_or_else(|Cause| {
		panic!("{} unreadable: {Cause}", Path.display())
	})
}

/// The policy path relative to the Land root.
const PolicyPath:&str =
	"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts";

/// Assert the pinned counts and row invariants.
fn Check(Rows:&[Reverse::Project::Route::Struct]) {
	let Notifications = Rows
		.iter()
		.filter(|Each| Each.Kind == "Notification")
		.count();

	let Requests = Rows.iter().filter(|Each| Each.Kind == "Request").count();

	let Keys:BTreeSet<&str> =
		Rows.iter().map(|Each| Each.Key.as_str()).collect();

	assert_eq!(Rows.len(), 688, "derived rows");

	assert_eq!(Notifications, 347, "derived notification rows");

	assert_eq!(Requests, 341, "derived request rows");

	assert_eq!(Keys.len(), 684, "derived distinct keys");

	for Each in Rows {
		assert!(!Each.Key.is_empty(), "empty key");

		assert!(!Each.Shape.is_empty(), "{} empty shape", Each.Key);

		assert!(!Each.Proxy.is_empty(), "{} empty proxy", Each.Key);

		assert!(!Each.Family.is_empty(), "{} empty family", Each.Key);

		assert_eq!(
			Each.HandlerId,
			format!("Reverse.ts#{}", Each.Key),
			"{} handler id",
			Each.Key
		);

		let Family = Each.Source.split(':').next().unwrap_or("");

		assert!(
			["Mountain", "Policy", "HandTable"].contains(&Family),
			"{} source family `{Family}`",
			Each.Key
		);
	}
}

#[test]
fn Route_Facts_Derive() {
	let Rows = Reverse::Fn(&Root()).expect("reverse rows derive");

	Check(&Rows);
}

#[test]
fn Policy_Section_Matches_Derived_Rows() {
	let Rows = Reverse::Fn(&Root()).expect("reverse rows derive");

	let Current = Read(&Root().join(PolicyPath));

	let Rendered = ReverseCodegen::RenderPolicy(&Rows, &Current)
		.expect("the RouteFacts section renders");

	assert_eq!(
		Rendered, Current,
		"the committed RouteFacts section is not the derived projection"
	);
}

#[test]
fn Route_Facts_Are_Not_Parsed_From_Policy() {
	// The policy parser must ignore the generated RouteFacts section: replace
	// it with an empty array and prove the authored policy still parses.
	let Current = Read(&Root().join(PolicyPath));

	let Start = Current
		.find("export const RouteFacts")
		.expect("the policy has a RouteFacts section");

	let End = Current[Start..]
		.find("\nexport const LegacyAliasGroups")
		.map(|Offset| Start + Offset)
		.expect("the policy has a LegacyAliasGroups marker");

	let Mutated = format!(
		"{}export const RouteFacts: ReadonlyArray<{{ readonly Key: string; readonly Kind: \"Notification\" | \"Request\"; readonly Shape: string; readonly Proxy: string }}> = [];\n{}",
		&Current[..Start],
		&Current[End..]
	);

	let Parsed = Reverse::Extract::Fn(&Mutated, "mutated ReversePolicy.ts")
		.expect("the policy parses without its RouteFacts rows");

	assert!(
		!Parsed.RouteKeys.is_empty(),
		"the RouteKeyGroups allowlist was not read"
	);

	assert!(
		!Parsed.RouteBindings.is_empty(),
		"the RouteBindings targets were not read"
	);

	assert!(
		!Parsed.RouteKinds.is_empty(),
		"the RouteKindOverrides kinds were not read"
	);

	// The derived rows are stable across two runs (deterministic scan).
	let Rows = Reverse::Fn(&Root()).expect("reverse rows derive");

	let Again = Reverse::Fn(&Root()).expect("reverse rows derive again");

	assert_eq!(Rows, Again, "derivation is not deterministic");
}
