//! # Maintain::Test::Export: tests for `Build::Export`
//!
//! ## What this is
//!
//! Tests for the export runner's functional driver: `Run` folds the derived
//! plan through `Store::Procedure::Advance` (`resolve`, `derive`), an unknown
//! hook is refused by name so remaining steps stay `Pending`, every
//! `Store::Procedure::Export_Handlers` hook has an arm, `package` digests a
//! present bundle or refuses its absence, and `settle` names its digest,
//! command and gate.
//!
//! ## What it refuses
//!
//! - Nothing at this level: an assertion failure fails the test.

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

use std::{collections::HashMap, path::PathBuf};

use Maintain::Build::Export;

/// The planned steps for `Procedure/Export`.
fn Planned() -> Vec<Store::Step::Type> {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Export")
		.expect("the export port is declared");

	Store::Procedure::Plan(&Port, "debug-mountain", "input-abc")
		.expect("plans the export steps")
}

/// The fixture context the handlers digest.
fn Context() -> Export::Context {
	Export::Context {
		Profile:String::from("debug-mountain"),

		Knowledge:PathBuf::from("Knowledge.redb"),

		Constraint:Store::Constraint::Type {
			Id:String::from("Active"),

			Host:String::from("Desktop"),

			Required:vec![
				String::from("CommandRelay"),
				String::from("Window"),
				String::from("DocumentService"),
			],

			Forbidden:Vec::new(),
		},

		Selection:Store::Selection::Type {
			Id:String::from("Active"),

			Composition:String::from("Desktop+Sky"),

			Host:String::from("Desktop"),
		},

		Root:PathBuf::from("."),

		Rest:String::from("Rest"),

		Environment:HashMap::new(),

		Config:Maintain::Configuration::Struct {
			Version:String::from("1"),

			Workbench:None,

			Features:None,

			Binary:None,

			Profiles:HashMap::new(),

			Templates:None,

			EnvironmentPrefixes:None,

			BuildCommands:None,

			EnvironmentVariables:None,

			CLI:None,
		},

		BuildArgs:Vec::new(),
	}
}

#[test]
fn run_folds_the_first_two_steps_to_ran() {
	let Plan:Vec<Store::Step::Type> = Planned().into_iter().take(2).collect();

	assert_eq!(
		Plan.iter().map(|Each| Each.Id.as_str()).collect::<Vec<_>>(),
		vec!["Procedure/Export/resolve", "Procedure/Export/derive"],
		"the plan holds the first two steps"
	);

	let (Steps, Result) = Export::Run(&Plan, &Context());

	assert!(Result.is_ok(), "both pure steps run: {Result:?}");

	assert_eq!(Steps.len(), Plan.len(), "the fold keeps every step");

	assert_eq!(
		Steps.iter().map(|Each| Each.Id.as_str()).collect::<Vec<_>>(),
		vec!["Procedure/Export/resolve", "Procedure/Export/derive"],
		"the fold keeps the plan order"
	);

	let Resolve = Steps
		.iter()
		.find(|Each| Each.Id == "Procedure/Export/resolve")
		.expect("the resolve step survives");

	assert_eq!(Resolve.Outcome, "Ran");

	assert_eq!(
		Resolve.Digest,
		Store::Model::Digest_Of("Desktop|CommandRelay,Window,DocumentService|"),
		"resolve digests the constraint row"
	);

	assert_eq!(Resolve.Digest.len(), 64);

	assert!(
		Resolve.Digest.chars().all(|Char| Char.is_ascii_hexdigit()),
		"resolve digest `{}` is hex",
		Resolve.Digest
	);

	assert_eq!(Resolve.Command, "Constraint::From");

	assert_eq!(Resolve.Gate, "cargo test -p Store --test Constraint");

	let Derive = Steps
		.iter()
		.find(|Each| Each.Id == "Procedure/Export/derive")
		.expect("the derive step survives");

	assert_eq!(Derive.Outcome, "Ran");

	assert_eq!(
		Derive.Digest,
		Store::Model::Digest_Of("Desktop+Sky|Desktop"),
		"derive digests the selection row"
	);

	assert_eq!(Derive.Digest.len(), 64);

	assert!(
		Derive.Digest.chars().all(|Char| Char.is_ascii_hexdigit()),
		"derive digest `{}` is hex",
		Derive.Digest
	);

	assert_eq!(Derive.Command, "Selection::Derive");

	assert_eq!(Derive.Gate, "cargo test -p Store --test Selection");
}

#[test]
fn run_refuses_unknown_export_hook_by_name() {
	let mut PlannedSteps = Planned();

	let mut Step = PlannedSteps.remove(0);

	Step.Id = String::from("Procedure/Export/widget");

	let Plan = vec![Step];

	let (Steps, Result) = Export::Run(&Plan, &Context());

	assert_eq!(Steps.len(), Plan.len(), "the fold keeps every step");

	let Refused = Steps
		.iter()
		.find(|Each| Each.Id == "Procedure/Export/widget")
		.expect("the fabricated step survives");

	assert_eq!(Refused.Outcome, "Refused");

	let Cause = Result.unwrap_err();

	assert_eq!(
		Cause, "unknown export hook: widget",
		"the refusal names the unknown hook, got: {Cause}"
	);
}

#[test]
fn every_hook_resolves_to_a_handler() {
	for Hook in [
		"resolve", "derive", "compile", "stage", "build", "package", "verify",
		"settle",
	] {
		assert!(
			Export::Handler_For(Hook).is_some(),
			"Handler_For resolves `{Hook}`"
		);
	}
}

#[test]
fn package_digests_the_bundle_or_refuses_its_absence() {
	let Root = std::env::temp_dir()
		.join(format!("maintain-export-package-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let Bundle =
		Root.join("Element/Mountain/Target/debug/bundle/macos/Mountain.app");

	let mut Fixture = Context();

	Fixture.Root = Root.clone();

	let Handler = Export::Handler_For("package").expect("package handler");

	let Cause = match Handler(&Fixture) {
		Ok(_) => panic!("the bundle is absent"),

		Err(Cause) => Cause,
	};

	assert!(
		Cause.contains("bundle absent"),
		"the refusal names the absence, got: {Cause}"
	);

	assert!(
		Cause.contains(&Bundle.display().to_string()),
		"the refusal names the path, got: {Cause}"
	);

	std::fs::create_dir_all(&Bundle).expect("creates the bundle directory");

	std::fs::write(Bundle.join("Mountain"), b"binary")
		.expect("writes the bundle binary");

	let Outcome = Handler(&Fixture).expect("digests the present bundle");

	assert_eq!(Outcome.Digest.len(), 64);

	assert!(
		Outcome.Digest.chars().all(|Char| Char.is_ascii_hexdigit()),
		"package digest `{}` is hex",
		Outcome.Digest
	);

	assert_eq!(Outcome.Command, "Publish::Digest");

	assert_eq!(Outcome.Gate, "bundle present");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn settle_handler_digests_the_profile() {
	let Handler = Export::Handler_For("settle").expect("settle handler");

	let Outcome = Handler(&Context()).expect("settle names its digest");

	assert_eq!(
		Outcome.Digest,
		Store::Model::Digest_Of("settle|debug-mountain"),
		"settle digests the profile"
	);

	assert_eq!(Outcome.Digest.len(), 64);

	assert_eq!(Outcome.Command, "Export::Settle");

	assert_eq!(Outcome.Gate, "Every_Settled_Step_Has_A_Receipt");
}

#[test]
fn every_export_hook_has_a_handler_arm() {
	let Source = include_str!("../Configuration/Source/Build/Export.rs");

	for Hook in Store::Procedure::Export_Handlers {
		assert!(
			Source.contains(&format!("\"{Hook}\"")),
			"the export runner has a handler arm for `{Hook}`"
		);

		assert!(
			Export::Handler_For(Hook).is_some(),
			"Handler_For resolves `{Hook}`"
		);
	}

	assert!(
		Export::Handler_For("retire").is_none(),
		"retire is terminal and has no handler"
	);
}
