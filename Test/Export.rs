//! Tests for `Build::Export`, the export runner's functional driver.
//!
//! `Run` folds the derived export plan through `Store::Export::Advance`: the
//! two pure hooks (`resolve`, `derive`) run with real digests, and the first
//! unwired effect hook (`build`) is refused, stopping the fold so the
//! remaining steps stay `Pending`. Unit tests never run `Rest server`: the
//! passing fold takes only the first two steps, and the refusal fold drops
//! `compile`/`stage`. Every hook in `Store::Export::Handlers` has a handler
//! arm, and `compile`, `stage` and `verify` resolve to handlers.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use std::path::PathBuf;

use Maintain::Build::Export;

/// The planned steps for `Procedure/Export`.
fn Planned() -> Vec<Store::Export::Type> {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Export")
		.expect("the export port is declared");

	Store::Export::Plan(&Port, "debug-mountain", "input-abc")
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

		Environment:Vec::new(),
	}
}

#[test]
fn run_folds_the_first_two_steps_to_ran() {
	let Plan:Vec<Store::Export::Type> = Planned().into_iter().take(2).collect();

	assert_eq!(
		Plan.iter().map(|Each| Each.Id.as_str()).collect::<Vec<_>>(),
		vec!["export/resolve", "export/derive"],
		"the plan holds the first two steps"
	);

	let (Steps, Result) = Export::Run(&Plan, &Context());

	assert!(Result.is_ok(), "both pure steps run: {Result:?}");

	assert_eq!(Steps.len(), Plan.len(), "the fold keeps every step");

	assert_eq!(
		Steps.iter().map(|Each| Each.Id.as_str()).collect::<Vec<_>>(),
		vec!["export/resolve", "export/derive"],
		"the fold keeps the plan order"
	);

	let Resolve = Steps
		.iter()
		.find(|Each| Each.Id == "export/resolve")
		.expect("the resolve step survives");

	assert_eq!(Resolve.Outcome, "Ran");

	assert_eq!(
		Resolve.Digest,
		Store::Model::Digest_Of(
			"Desktop|CommandRelay,Window,DocumentService|"
		),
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
		.find(|Each| Each.Id == "export/derive")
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
fn run_refuses_build_as_not_wired_without_running_compile() {
	let Plan:Vec<Store::Export::Type> = Planned()
		.into_iter()
		.filter(|Each| {
			!matches!(Each.Id.as_str(), "export/compile" | "export/stage")
		})
		.collect();

	let (Steps, Result) = Export::Run(&Plan, &Context());

	assert_eq!(Steps.len(), Plan.len(), "the fold keeps every step");

	for Id in ["export/resolve", "export/derive"] {
		let Step = Steps
			.iter()
			.find(|Each| Each.Id == Id)
			.expect("the pure step survives");

		assert_eq!(Step.Outcome, "Ran", "`{Id}` ran");
	}

	let Build = Steps
		.iter()
		.find(|Each| Each.Id == "export/build")
		.expect("the build step survives");

	assert_eq!(Build.Outcome, "Refused");

	for Id in ["export/package", "export/verify", "export/settle"] {
		let Step = Steps
			.iter()
			.find(|Each| Each.Id == Id)
			.expect("the later step survives");

		assert_eq!(Step.Outcome, "Pending", "`{Id}` stays Pending");
	}

	let Cause = Result.unwrap_err();

	assert!(
		Cause.contains("handler not wired: build"),
		"the refusal names the unwired hook, got: {Cause}"
	);
}

#[test]
fn effect_handlers_resolve_for_compile_stage_and_verify() {
	for Hook in ["compile", "stage", "verify"] {
		assert!(
			Export::Handler_For(Hook).is_some(),
			"Handler_For resolves `{Hook}`"
		);
	}
}

#[test]
fn every_export_hook_has_a_handler_arm() {
	let Source =
		include_str!("../Configuration/Source/Build/Export.rs");

	for Hook in Store::Export::Handlers {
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
