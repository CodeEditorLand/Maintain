//! # Maintain::Test::Infer: tests for `Build::Infer`
//!
//! ## What this is
//!
//! Tests for the inference runner's functional driver: `Run` folds the derived
//! plan through `Store::Procedure::Advance` (`scan`, `parse`, `extract`,
//! `settle`, `verify`); every `Store::Procedure::Infer_Handlers` hook has a
//! handler arm, a failing `Rest facts` is refused by name and the fold stops so
//! remaining steps stay `Pending`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: an assertion failure fails the test.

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

use Maintain::Build::Infer;

/// The planned steps for `Procedure/Infer`.
fn Planned() -> Vec<Store::Step::Type> {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Infer")
		.expect("the infer port is declared");

	Store::Procedure::Plan(&Port, "Infer", "working-tree")
		.expect("plans the infer steps")
}

/// The fixture context the handlers digest.
fn Context() -> Infer::Context {
	Infer::Context {
		Profile:String::from("Infer"),

		Knowledge:PathBuf::from("Knowledge.redb"),

		// The test binary runs from the package root (`Element/Maintain`), so
		// `../..` is the Land root that carries the pinned upstream.
		Root:PathBuf::from("../.."),

		Rest:String::from("Rest"),

		Environment:Vec::new(),
	}
}

#[test]
fn plan_derives_one_pending_step_per_infer_hook_in_order() {
	let Steps = Planned();

	assert_eq!(
		Steps.iter().map(|Each| Each.Id.as_str()).collect::<Vec<_>>(),
		vec![
			"Procedure/Infer/scan",
			"Procedure/Infer/parse",
			"Procedure/Infer/extract",
			"Procedure/Infer/lower",
			"Procedure/Infer/project",
			"Procedure/Infer/verify",
			"Procedure/Infer/settle",
		],
		"the plan has one step per non-retire infer hook, in port order"
	);

	for Step in &Steps {
		assert_eq!(Step.Procedure, "Procedure/Infer");

		assert_eq!(Step.Outcome, "Pending");

		assert_eq!(Step.Digest.len(), 64);
	}
}

#[test]
fn run_folds_scan_to_ran_and_refuses_parse_when_rest_fails() {
	let Plan = Planned();

	let Fixture = Infer::Context {
		Rest:String::from("/usr/bin/false"),

		..Context()
	};

	let (Steps, Outcome) = Infer::Run(&Plan, &Fixture);

	let Cause = Outcome.expect_err("Rest facts fails");

	assert!(
		Cause.contains("Rest facts")
			&& Cause.contains("exited")
			&& Cause.contains("did not complete"),
		"the refusal names the command and exit, got: {Cause}"
	);

	let Scan = Steps
		.iter()
		.find(|Each| Each.Id == "Procedure/Infer/scan")
		.expect("the scan step survives");

	assert_eq!(Scan.Outcome, "Ran");

	assert_eq!(Scan.Command, "Rest facts scan");

	assert_eq!(Scan.Gate, "upstream present");

	let Parse = Steps
		.iter()
		.find(|Each| Each.Id == "Procedure/Infer/parse")
		.expect("the parse step survives");

	assert_eq!(Parse.Outcome, "Refused");

	for Step in Steps.iter().skip(2) {
		assert_eq!(Step.Outcome, "Pending", "later steps stay pending");
	}
}

#[test]
fn parse_runs_rest_facts_and_extract_refuses_without_a_store() {
	let Plan = Planned();

	let Fixture = Infer::Context {
		Rest:String::from("/usr/bin/true"),

		..Context()
	};

	let (Steps, Outcome) = Infer::Run(&Plan, &Fixture);

	let Cause = Outcome.expect_err("the store is absent at extract");

	assert!(
		Cause.contains("store absent"),
		"the refusal names the absent store, got: {Cause}"
	);

	let Parse = Steps
		.iter()
		.find(|Each| Each.Id == "Procedure/Infer/parse")
		.expect("the parse step survives");

	assert_eq!(Parse.Outcome, "Ran");

	assert_eq!(Parse.Command, "Rest facts");

	assert_eq!(Parse.Gate, "Rest facts exited 0");

	let Extract = Steps
		.iter()
		.find(|Each| Each.Id == "Procedure/Infer/extract")
		.expect("the extract step survives");

	assert_eq!(Extract.Outcome, "Refused");
}

#[test]
fn scan_refuses_an_absent_upstream_root() {
	let Root = std::env::temp_dir().join(format!(
		"maintain-infer-absent-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let Fixture = Infer::Context {
		Profile:String::from("Infer"),

		Knowledge:Root.join("Knowledge.redb"),

		Root:Root.clone(),

		Rest:String::from("Rest"),

		Environment:Vec::new(),
	};

	let Handler = Infer::Handler_For("scan").expect("scan handler");

	let Cause = match Handler(&Fixture) {
		Ok(_) => panic!("the upstream root is absent"),

		Err(Cause) => Cause,
	};

	assert!(
		Cause.contains("upstream absent"),
		"the refusal names the absence, got: {Cause}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn settle_handler_digests_the_profile() {
	let Handler = Infer::Handler_For("settle").expect("settle handler");

	let Outcome = Handler(&Context()).expect("settle names its digest");

	assert_eq!(Outcome.Digest, Store::Model::Digest_Of("settle|Infer"));

	assert_eq!(Outcome.Digest.len(), 64);

	assert_eq!(Outcome.Command, "Infer::Settle");

	assert_eq!(Outcome.Gate, "Every_Settled_Step_Has_A_Receipt");
}

#[test]
fn verify_handler_reports_zero_diagnostics_without_a_store() {
	let Handler = Infer::Handler_For("verify").expect("verify handler");

	let Outcome = Handler(&Context()).expect("verify without a store");

	assert_eq!(Outcome.Command, "Store::Check::Run");

	assert_eq!(Outcome.Gate, "0 diagnostics");
}

#[test]
fn lower_digests_the_editor_plan_and_refuses_when_absent() {
	let Root = std::env::temp_dir().join(format!(
		"maintain-infer-lower-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let Knowledge = Root.join("Knowledge.redb");

	Store::Host::Write(&Knowledge, &Store::Host::Defaults())
		.expect("creates the store");

	let Fixture = Infer::Context {
		Profile:String::from("Infer"),

		Knowledge:Knowledge.clone(),

		Root:Root.clone(),

		Rest:String::from("Rest"),

		Environment:Vec::new(),
	};

	let Handler = Infer::Handler_For("lower").expect("lower handler");

	let Cause = match Handler(&Fixture) {
		Ok(_) => panic!("the Editor plan is absent"),

		Err(Cause) => Cause,
	};

	assert!(
		Cause.contains("plan `Editor` is absent"),
		"the refusal names the missing plan, got: {Cause}"
	);

	let Text = String::from("{\"Schema\":\"Land.BehaviouralIR/0\"}");

	Store::Plan::Write(
		&Knowledge,
		&[Store::Plan::Type {
			Id:String::from("Editor"),

			Schema:String::from("Land.BehaviouralIR/0"),

			Revision:String::from("working-tree"),

			Digest:Store::Model::Digest_Of(&Text),

			Text:Text.clone(),

			Derivation:String::from("test"),
		}],
	)
	.expect("writes the Editor plan");

	let Outcome = Handler(&Fixture).expect("digests the Editor plan");

	assert_eq!(Outcome.Digest, Store::Model::Digest_Of(&Text));

	assert_eq!(Outcome.Command, "Store::Plan::Read");

	assert_eq!(Outcome.Gate, "plan Editor present");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn every_infer_hook_has_a_handler_arm() {
	let Source = include_str!("../Configuration/Source/Build/Infer.rs");

	for Hook in Store::Procedure::Infer_Handlers {
		assert!(
			Source.contains(&format!("\"{Hook}\"")),
			"the infer runner has a handler arm for `{Hook}`"
		);

		assert!(
			Infer::Handler_For(Hook).is_some(),
			"Handler_For resolves `{Hook}`"
		);
	}

	assert!(
		Infer::Handler_For("retire").is_none(),
		"retire is terminal and has no handler"
	);

	assert!(
		Infer::Handler_For("bogus").is_none(),
		"an unknown hook has no handler"
	);
}
