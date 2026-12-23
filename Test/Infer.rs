//! # LibraryMaintain::Test::Infer: tests for `Build::Infer`
//!
//! ## Contract
//!
//! - `Infer::Run(<Plan>, <Context>)`: folds the derived plan through
//!   `Store::Procedure::Advance` in port order (`scan`, `parse`, `extract`,
//!   `lower`, `project`, `verify`, `settle`).
//! - Refuses a failing `Rest facts` command by name and stops the fold so later
//!   steps stay `Pending` (mechanism: `Result` carrying the command and exit).
//! - `Infer::Handler_For(<Hook>)`: resolves every
//!   `Store::Procedure::Infer_Handlers` hook and returns `None` for `retire`
//!   and unknown hooks.
//! - Every declared infer hook dispatches through `Handler_For` and the runner:
//!   a one-step plan for each hook is marked `Ran` or `Refused`, never refused
//!   as an unknown hook.
//! - `MUST` refuse an absent upstream root, an absent store, and an absent
//!   source module, naming the cause.
//!
//! ## Limits
//!
//! - Proves only the fixture contexts and temporary directories here; it does
//!   not run a real upstream scan or build a store from real input.
//! - Nothing at this level: an assertion failure fails the test.
//!
//! Test harness: the test functions share the `Planned`, `Context` and
//! `DispatchContext` fixtures.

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

use LibraryMaintain::Build::Infer;

/// The planned steps for `Procedure/Infer`.
fn Planned() -> Vec<Store::Step::Type> {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Infer")
		.expect("the infer port is declared");

	Store::Procedure::Plan(&Port, "Infer", "working-tree")
		.expect("plans the infer steps")
}

/// The fixture context the handlers digest.
fn Context() -> Infer::Context {
	Infer::Context {
		Environment:Vec::new(),

		Knowledge:PathBuf::from("Knowledge.redb"),

		// The test binary runs from the package root (`Element/Maintain`), so
		// `../..` is the Land root that carries the pinned upstream.
		Profile:String::from("Infer"),

		Rest:String::from("Rest"),

		Root:PathBuf::from("../.."),
	}
}

/// A context whose handlers fail safely without touching the tree: the root
/// has no upstream checkout, the store is absent and the Rest binary is absent.
fn DispatchContext() -> (Infer::Context, PathBuf) {
	let Root = std::env::temp_dir()
		.join(format!("maintain-infer-dispatch-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let Fixture = Infer::Context {
		Environment:Vec::new(),

		Knowledge:Root.join("Knowledge.redb"),

		Profile:String::from("Infer"),

		Rest:Root.join("Rest-absent").display().to_string(),

		Root:Root.clone(),
	};

	(Fixture, Root)
}

/// Assert the plan holds one pending digest step per non-retire infer hook
/// in port order.
#[test]
fn plan_derives_one_pending_step_per_infer_hook_in_order() {
	let Steps = Planned();

	assert_eq!(
		Steps.iter().map(|Each| Each.ID.as_str()).collect::<Vec<_>>(),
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

/// Assert `scan` runs, a failing `Rest facts` refuses `parse` by name, and
/// later steps stay pending.
#[test]
fn run_folds_scan_to_ran_and_refuses_parse_when_rest_fails() {
	let Plan = Planned();

	let Fixture =
		Infer::Context { Rest:String::from("/usr/bin/false"), ..Context() };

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
		.find(|Each| Each.ID == "Procedure/Infer/scan")
		.expect("the scan step survives");

	assert_eq!(Scan.Outcome, "Ran");

	assert_eq!(Scan.Command, "Rest facts scan");

	assert_eq!(Scan.Gate, "upstream present");

	assert_eq!(
		Steps
			.iter()
			.find(|Each| Each.ID == "Procedure/Infer/parse")
			.expect("the parse step survives")
			.Outcome,
		"Refused"
	);

	for Step in Steps.iter().skip(2) {
		assert_eq!(Step.Outcome, "Pending", "later steps stay pending");
	}
}

/// Assert `parse` runs `Rest facts` and `extract` refuses without a store.
#[test]
fn parse_runs_rest_facts_and_extract_refuses_without_a_store() {
	let Plan = Planned();

	let Fixture =
		Infer::Context { Rest:String::from("/usr/bin/true"), ..Context() };

	let (Steps, Outcome) = Infer::Run(&Plan, &Fixture);

	let Cause = Outcome.expect_err("the store is absent at extract");

	assert!(
		Cause.contains("store absent"),
		"the refusal names the absent store, got: {Cause}"
	);

	let Parse = Steps
		.iter()
		.find(|Each| Each.ID == "Procedure/Infer/parse")
		.expect("the parse step survives");

	assert_eq!(Parse.Outcome, "Ran");

	assert_eq!(Parse.Command, "Rest facts");

	assert_eq!(Parse.Gate, "Rest facts exited 0");

	assert_eq!(
		Steps
			.iter()
			.find(|Each| Each.ID == "Procedure/Infer/extract")
			.expect("the extract step survives")
			.Outcome,
		"Refused"
	);
}

/// Assert the `scan` handler refuses a root with no upstream checkout.
#[test]
fn scan_refuses_an_absent_upstream_root() {
	let Root = std::env::temp_dir()
		.join(format!("maintain-infer-absent-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let Fixture = Infer::Context {
		Environment:Vec::new(),

		Knowledge:Root.join("Knowledge.redb"),

		Profile:String::from("Infer"),

		Rest:String::from("Rest"),

		Root:Root.clone(),
	};

	let Cause =
		match Infer::Handler_For("scan").expect("scan handler")(&Fixture) {
			Ok(_) => panic!("the upstream root is absent"),

			Err(Cause) => Cause,
		};

	assert!(
		Cause.contains("upstream absent"),
		"the refusal names the absence, got: {Cause}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// Assert the `settle` handler reports the profile digest, command and gate.
#[test]
fn settle_handler_digests_the_profile() {
	let Handler = Infer::Handler_For("settle").expect("settle handler");

	let Outcome = Handler(&Context()).expect("settle names its digest");

	assert_eq!(Outcome.Digest, Projective::File::Digest_Of("settle|Infer"));

	assert_eq!(Outcome.Digest.len(), 64);

	assert_eq!(Outcome.Command, "Infer::Settle");

	assert_eq!(Outcome.Gate, "Every_Settled_Step_Has_A_Receipt");
}

/// Assert the `verify` handler reports zero diagnostics without a store.
#[test]
fn verify_handler_reports_zero_diagnostics_without_a_store() {
	let Handler = Infer::Handler_For("verify").expect("verify handler");

	let Outcome = Handler(&Context()).expect("verify without a store");

	assert_eq!(Outcome.Command, "Store::Check::Run::Fn");

	assert_eq!(Outcome.Gate, "0 diagnostics");
}

/// Assert the `lower` handler refuses an absent store, then an absent source
/// module after the store exists.
#[test]
fn lower_refuses_an_absent_store_and_an_absent_source() {
	let Root = std::env::temp_dir()
		.join(format!("maintain-infer-lower-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let Knowledge = Root.join("Knowledge.redb");

	let Handler = Infer::Handler_For("lower").expect("lower handler");

	let Fixture = Infer::Context {
		Environment:Vec::new(),

		Knowledge:Knowledge.clone(),

		Profile:String::from("Infer"),

		Rest:String::from("Rest"),

		Root:Root.clone(),
	};

	let Cause = match Handler(&Fixture) {
		Ok(_) => panic!("the store is absent"),

		Err(Cause) => Cause,
	};

	assert!(
		Cause.contains("store absent"),
		"the refusal names the absent store, got: {Cause}"
	);

	Store::Host::Write(&Knowledge, &Store::Host::Defaults())
		.expect("creates the store");

	let Cause = match Handler(&Fixture) {
		Ok(_) => panic!("the source module is absent"),

		Err(Cause) => Cause,
	};

	assert!(
		Cause.contains("derive Editor plan"),
		"the refusal names the derive cause, got: {Cause}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// Assert every declared infer hook resolves to a handler and a one-step plan
/// reaches that handler through the runner, while `retire` and an unknown
/// hook have none.
#[test]
fn every_infer_hook_has_a_handler_arm() {
	let Plan = Planned();

	let (Fixture, Root) = DispatchContext();

	for Hook in Store::Procedure::Infer_Handlers {
		assert!(
			Infer::Handler_For(Hook).is_some(),
			"Handler_For resolves `{Hook}`"
		);

		let Step = Plan
			.iter()
			.find(|Each| Each.ID.rsplit('/').next() == Some(Hook))
			.unwrap_or_else(|| panic!("the plan has a step for `{Hook}`"))
			.clone();

		let (Steps, Outcome) = Infer::Run(&[Step], &Fixture);

		if let Err(Cause) = &Outcome {
			assert!(
				!Cause.contains(&format!("unknown infer hook: {Hook}")),
				"the runner dispatches `{Hook}` to its handler, got: {Cause}"
			);
		}

		let Folded = Steps
			.iter()
			.find(|Each| Each.ID.ends_with(&format!("/{Hook}")))
			.expect("the dispatched step survives");

		assert!(
			Folded.Outcome == "Ran" || Folded.Outcome == "Refused",
			"the runner marks `{Hook}` Ran or Refused, got: {}",
			Folded.Outcome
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

	let _ = std::fs::remove_dir_all(&Root);
}
