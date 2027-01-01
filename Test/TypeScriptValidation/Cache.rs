//! # Test::TypeScriptValidation::Cache: per-file tsrs outcome cache matrix
//!
//! ## Contract
//!
//! - `ColdWarmInputConfigAndDisabledCacheMatrix`: the first valid generated
//!   `.ts` check is a `Miss`/`Cold`, records one `maintain-typescript-validity`
//!   pass marker and makes the next check a `Hit`/`Current` without rerunning
//!   tsrs; editing the file content misses with `Input_Changed`; creating or
//!   editing the nearest `tsconfig.json` misses with `Configuration_Changed`;
//!   the explicit force recheck reports `Uncached`/`Always_Run` and reruns; a
//!   disabled cache (`LAND_REACTOR_BUILD=0`) reports
//!   `Uncached`/`Cache_Disabled` and writes no marker.
//! - `FailedOutcomeIsNeverCachedAndEvictsStalePass`: an invalid generated file
//!   is refused with its tsrs diagnostic and records no marker; a valid file
//!   records one pass marker; replacing the content with invalid text fails and
//!   evicts the slot's previous pass marker; `Cache::Invalidate` removes a
//!   recorded pass marker and `Cache::Probe` then misses.
//! - `MUST` use temporary roots, serialize every test and every environment
//!   mutation through one guard, and restore every variable.
//!
//! ## Limits
//!
//! - Runs the real in-process tsrs gate on tiny valid/invalid scripts; it does
//!   not enumerate diagnostics or benchmark the cache.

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

use std::path::Path;

use Hosted::Stage::{Cache_Status, Why_Rebuilt};
use LibraryMaintain::Gate::Generation::At::TypeScript_Validity_Check_At::Cache;

fn Generation_Ledger(
	Output: &str,
) -> LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
	LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
		Schema: String::from("Land.Generation/1"),

		Generators: vec![
			LibraryMaintain::Registry::Ledger::Row::LedgerRowRow {
				ID: String::from("Test.TypeScript"),

				Owner: String::from("Test"),

				Producer: String::from("Test"),

				Source: String::from("Element/Test/Source.rs"),

				Status: String::from("Registered"),

				Model: String::from("test generated TypeScript"),

				Inputs: Vec::new(),

				Outputs: vec![Output.to_string()],

				Renderer: String::from("tsrs"),

				Effect: String::from("test"),

				Gate: String::from("TypeScriptValidity"),

				..Default::default()
			},
		],

		..Default::default()
	}
}

fn Digest(File: &Path) -> String {

	Hosted::Digest::File::Fn(File).expect("file digest")
}

fn Probe_Hit(Root: &Path, File: &Path) -> bool {

	Cache::Probe(Root, File, &Digest(File))
		.expect("valid cache identity")
		.Is_Hit()
}

fn Marker_Count_Of_File(Root: &Path, File: &Path) -> usize {

	Marker_Count::Fn(
		Root,

		Cache::Namespace,

		&Hosted::Path::Relative_Or::Fn(Root, File),
	)
}

fn Assert_Stage(Cache: Cache_Status, Why: Why_Rebuilt, Success: bool) {

	let Stage = Capture::Last::Fn("Maintain.TypeScriptValidity");

	assert_eq!(Stage.Cache, Cache, "stage cache status");

	assert_eq!(Stage.Why_Rebuilt, Why, "stage rebuild reason");

	assert_eq!(Stage.Success, Success, "stage success");
}

#[test]
fn ColdWarmInputConfigAndDisabledCacheMatrix() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Root = Scratch::Dir::Fn("land-tsrs-cache", "matrix");

	let _Environment = Environment::Cache::Fn(&Root, true);

	let _Recheck =
		Environment::Set::Fn("LAND_TYPESCRIPT_VALIDITY_RECHECK", None);

	let Relative = "Element/Test/Generated/Sample.ts";

	let File = Scratch::Write::Fn(
		&Root,

		Relative,

		"export const Value: number = 1;\n",
	);

	let Ledger = Generation_Ledger(Relative);

	Capture::Clear::Fn();

	LibraryMaintain::Gate::Generation::At::TypeScript_Validity_Check_At::Check(
		&Root, &Ledger,
	)
	.expect("cold valid check");

	Assert_Stage(Cache_Status::Miss, Why_Rebuilt::Cold, true);

	assert_eq!(Marker_Count_Of_File(&Root, &File), 1);

	assert!(Probe_Hit(&Root, &File));

	// Warm: the recorded pass outcome is a hit and skips tsrs.
	Capture::Clear::Fn();

	LibraryMaintain::Gate::Generation::At::TypeScript_Validity_Check_At::Check(
		&Root, &Ledger,
	)
	.expect("warm valid check");

	Assert_Stage(Cache_Status::Hit, Why_Rebuilt::Current, true);

	assert_eq!(Marker_Count_Of_File(&Root, &File), 1);

	// Input change: the content digest changes the identity.
	Scratch::Write::Fn(&Root, Relative, "export const Value: number = 2;\n");

	Capture::Clear::Fn();

	LibraryMaintain::Gate::Generation::At::TypeScript_Validity_Check_At::Check(
		&Root, &Ledger,
	)
	.expect("input-changed valid check");

	Assert_Stage(Cache_Status::Miss, Why_Rebuilt::Input_Changed, true);

	assert!(Probe_Hit(&Root, &File));

	Capture::Clear::Fn();

	LibraryMaintain::Gate::Generation::At::TypeScript_Validity_Check_At::Check(
		&Root, &Ledger,
	)
	.expect("healed valid check");

	Assert_Stage(Cache_Status::Hit, Why_Rebuilt::Current, true);

	// Configuration change: the nearest tsconfig digest enters the identity.
	Scratch::Write::Fn(
		&Root,

		"tsconfig.json",

		"{\"compilerOptions\":{\"strict\":true}}\n",
	);

	Capture::Clear::Fn();

	LibraryMaintain::Gate::Generation::At::TypeScript_Validity_Check_At::Check(
		&Root, &Ledger,
	)
	.expect("config-changed valid check");

	Assert_Stage(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed, true);

	assert!(Probe_Hit(&Root, &File));

	Scratch::Write::Fn(
		&Root,

		"tsconfig.json",

		"{\"compilerOptions\":{\"strict\":false}}\n",
	);

	Capture::Clear::Fn();

	LibraryMaintain::Gate::Generation::At::TypeScript_Validity_Check_At::Check(
		&Root, &Ledger,
	)
	.expect("second config-changed valid check");

	Assert_Stage(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed, true);

	// Forced recheck bypasses the probe and refreshes the pass marker.
	let _Forced =
		Environment::Set::Fn("LAND_TYPESCRIPT_VALIDITY_RECHECK", Some("1"));

	Capture::Clear::Fn();

	LibraryMaintain::Gate::Generation::At::TypeScript_Validity_Check_At::Check(
		&Root, &Ledger,
	)
	.expect("forced valid check");

	Assert_Stage(Cache_Status::Uncached, Why_Rebuilt::Always_Run, true);

	drop(_Forced);

	assert!(Probe_Hit(&Root, &File));

	// Disabled cache: every file reruns and no marker is written.
	let Disabled = Scratch::Dir::Fn("land-tsrs-cache", "disabled");

	let _Disabled = Environment::Cache::Fn(&Disabled, false);

	let _Disabled_Recheck =
		Environment::Set::Fn("LAND_TYPESCRIPT_VALIDITY_RECHECK", None);

	let Disabled_File = Scratch::Write::Fn(
		&Disabled,

		Relative,

		"export const Value: number = 3;\n",
	);

	let Disabled_Ledger = Generation_Ledger(Relative);

	Capture::Clear::Fn();

	LibraryMaintain::Gate::Generation::At::TypeScript_Validity_Check_At::Check(
		&Disabled,

		&Disabled_Ledger,
	)
	.expect("disabled valid check");

	Assert_Stage(Cache_Status::Uncached, Why_Rebuilt::Cache_Disabled, true);

	assert_eq!(Marker_Count_Of_File(&Disabled, &Disabled_File), 0);

	let _ = std::fs::remove_dir_all(&Root);

	let _ = std::fs::remove_dir_all(&Disabled);
}

#[test]
fn FailedOutcomeIsNeverCachedAndEvictsStalePass() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Root = Scratch::Dir::Fn("land-tsrs-cache", "failure");

	let _Environment = Environment::Cache::Fn(&Root, true);

	let _Recheck =
		Environment::Set::Fn("LAND_TYPESCRIPT_VALIDITY_RECHECK", None);

	let Relative = "Element/Test/Generated/Broken.ts";

	let File = Scratch::Write::Fn(
		&Root,

		Relative,

		"export const Value: number = 1;\n",
	);

	let Ledger = Generation_Ledger(Relative);

	LibraryMaintain::Gate::Generation::At::TypeScript_Validity_Check_At::Check(
		&Root, &Ledger,
	)
	.expect("valid check records a pass");

	assert_eq!(Marker_Count_Of_File(&Root, &File), 1);

	assert!(Probe_Hit(&Root, &File));

	// Invalid content fails, records no new pass and evicts the slot's old
	// pass marker.
	Scratch::Write::Fn(
		&Root,

		Relative,

		"export const Value: number = \"not a number\";\n",
	);

	Capture::Clear::Fn();

	let Error = LibraryMaintain::Gate::Generation::At::TypeScript_Validity_Check_At::Check(
		&Root, &Ledger,
	)
	.expect_err("invalid generated TypeScript is refused");

	assert!(Error.contains("TS2322"), "tsrs diagnostic: {Error}");

	Assert_Stage(Cache_Status::Miss, Why_Rebuilt::Input_Changed, false);

	assert_eq!(Marker_Count_Of_File(&Root, &File), 0);

	assert!(!Probe_Hit(&Root, &File));

	// A cold invalid file records nothing either.
	let Cold = Scratch::Dir::Fn("land-tsrs-cache", "failure-cold");

	let _Cold_Environment = Environment::Cache::Fn(&Cold, true);

	let _Cold_Recheck =
		Environment::Set::Fn("LAND_TYPESCRIPT_VALIDITY_RECHECK", None);

	let Cold_File = Scratch::Write::Fn(
		&Cold,

		Relative,

		"export const Value: number = \"bad\";\n",
	);

	let Cold_Ledger = Generation_Ledger(Relative);

	Capture::Clear::Fn();

	let Cold_Error =
		LibraryMaintain::Gate::Generation::At::TypeScript_Validity_Check_At::Check(
			&Cold, &Cold_Ledger,
		)
		.expect_err("cold invalid generated TypeScript is refused");

	assert!(Cold_Error.contains("TS2322"), "tsrs diagnostic: {Cold_Error}");

	Assert_Stage(Cache_Status::Miss, Why_Rebuilt::Cold, false);

	assert_eq!(Marker_Count_Of_File(&Cold, &Cold_File), 0);

	assert!(!Probe_Hit(&Cold, &Cold_File));

	// Cache::Invalidate removes a recorded pass marker explicitly.
	Scratch::Write::Fn(&Root, Relative, "export const Value: number = 4;\n");

	LibraryMaintain::Gate::Generation::At::TypeScript_Validity_Check_At::Check(
		&Root, &Ledger,
	)
	.expect("valid check after fix");

	assert!(Probe_Hit(&Root, &File));

	assert!(Cache::Invalidate(&Root, &File, &Digest(&File)));

	assert!(!Probe_Hit(&Root, &File));

	assert_eq!(Marker_Count_Of_File(&Root, &File), 0);

	let _ = std::fs::remove_dir_all(&Root);

	let _ = std::fs::remove_dir_all(&Cold);
}

use TestSupport::{
	Environment,
	Scratch,
	Serial,
	Stage::{Capture, Marker_Count},
};
