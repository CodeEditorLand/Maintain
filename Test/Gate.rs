//! # LibraryMaintain::Test::Gate: gate outcome test
//!
//! ## Contract
//!
//! - `Gate::Fn() -> Vec<...>`: returns a non-empty list of gate outcomes, each
//!   with a `Passed` flag, `Name` and `Detail`; `MountainEffectClaimsCheck`,
//!   `TrackModelCheck` and `TypeScriptValidity` are named outcomes.
//! - `Mountain_Effect_Claims_Check` / `Track_Model_Check`: the committed
//!   `EffectClaims.rs` and `TrackModel.rs` match a fresh derivation.
//! - `Require_Fact(<missing>)`: refuses an absent effectClaims fact instead of
//!   reusing the committed generated file.
//! - `MUST` report every gate as passed.
//!
//! ## Limits
//!
//! - Proves only the aggregate gate result on this checkout; it does not
//!   isolate which check failed or test a failing gate.
//! - Nothing at this level: a failing gate or empty list fails the test.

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

use LibraryMaintain::Gate;

/// Assert the gate reports a non-empty outcome list and every outcome passed.
#[test]
fn Gate_Checks_All_Pass() {
	let Outcomes = Gate::Fn();

	assert!(!Outcomes.is_empty());

	for Each in &Outcomes {
		assert!(Each.Passed, "gate {} failed: {}", Each.Name, Each.Detail);
	}

	for Name in
		["MountainEffectClaimsCheck", "TrackModelCheck", "TypeScriptValidity"]
	{
		assert!(
			Outcomes.iter().any(|Each| Each.Name == Name),
			"gate {Name} is not wired into Gate::Fn"
		);
	}
}

/// The committed EffectClaims module equals a fresh Rest fact reflection.
#[test]
fn EffectClaimsCommittedFileMatchesFreshReflection() {
	LibraryMaintain::Gate::Mountain_Effect_Claims_Check()
		.expect("committed EffectClaims.rs matches the fresh reflection");
}

/// The committed TrackModel module equals a fresh Lower::Track derivation.
#[test]
fn TrackModelCommittedFileMatchesFreshDerivation() {
	LibraryMaintain::Gate::Track_Model_Check()
		.expect("committed TrackModel.rs matches the fresh derivation");
}

/// An absent effectClaims fact is refused, never silently reused.
#[test]
fn MissingEffectClaimsFactIsRefused() {
	let Missing = std::env::temp_dir().join(format!(
		"land-effect-claims-missing-{}.json",
		std::process::id()
	));

	let _ = std::fs::remove_file(&Missing);

	let Error =
		LibraryMaintain::Build::Mountain::EffectClaims::Require_Fact(&Missing)
			.expect_err("an absent effectClaims fact must be refused");

	assert!(
		Error.contains("effect claim facts absent"),
		"unexpected refusal: {Error}"
	);
}
