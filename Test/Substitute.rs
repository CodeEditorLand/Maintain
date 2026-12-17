//! Tests for `Build::Substitute`, the substitution runner's functional
//! driver.
//!
//! ## What this is
//!
//! `Run` folds the derived substitution plan through
//! `Store::Procedure::Advance`: `resolve` digests the service row with its
//! boundary holes and consumer mix, `contract` is refused by name until its
//! effect is wired, and the fold stops so the remaining steps stay `Pending`.
//! Every hook in `Store::Procedure::Substitute_Handlers` has a handler arm and
//! resolves to a handler; `settle` names its digest, command and gate;
//! `verify` reports the zero-diagnostic outcome without a store.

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

use std::collections::BTreeMap;
use std::path::PathBuf;

use Maintain::Build::Substitute;

/// The planned steps for `Procedure/Substitute`.
fn Planned() -> Vec<Store::Step::Type> {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Substitute")
		.expect("the substitute port is declared");

	Store::Procedure::Plan(&Port, "Substitute", "terminalService@vs/terminal.ts")
		.expect("plans the substitute steps")
}

/// The fixture context the handlers digest.
fn Context() -> Substitute::Context {
	let mut Consumers = BTreeMap::new();

	Consumers.insert(String::from("node"), 2usize);

	Consumers.insert(String::from("browser/common"), 1usize);

	Substitute::Context {
		Service:String::from("terminalService@vs/terminal.ts"),

		Symbol:String::from("ITerminalService"),

		Module:String::from("vs/terminal.ts"),

		Side:String::from("node"),

		Dependents:3,

		Holes:0,

		Consumers,

		Knowledge:PathBuf::from("Knowledge.redb"),

		Root:PathBuf::from("../.."),

		Rest:String::from("Rest"),

		Environment:Vec::new(),
	}
}

#[test]
fn plan_derives_one_pending_step_per_substitute_hook_in_order() {
	let Steps = Planned();

	assert_eq!(
		Steps.iter().map(|Each| Each.Id.as_str()).collect::<Vec<_>>(),
		vec![
			"Procedure/Substitute/resolve",
			"Procedure/Substitute/contract",
			"Procedure/Substitute/lower",
			"Procedure/Substitute/wire",
			"Procedure/Substitute/verify",
			"Procedure/Substitute/settle",
		],
		"the plan has one step per non-retire substitute hook, in port order"
	);

	for Step in &Steps {
		assert_eq!(Step.Procedure, "Procedure/Substitute");

		assert_eq!(Step.Outcome, "Pending");
	}
}

#[test]
fn run_folds_resolve_to_ran_and_refuses_contract_by_name() {
	let Plan = Planned();

	let (Steps, Outcome) = Substitute::Run(&Plan, &Context());

	let Cause = Outcome.expect_err("contract is not wired yet");

	assert!(
		Cause.contains("contract effect is not wired"),
		"the refusal names the unwired effect, got: {Cause}"
	);

	let Resolve = Steps
		.iter()
		.find(|Each| Each.Id == "Procedure/Substitute/resolve")
		.expect("the resolve step survives");

	assert_eq!(Resolve.Outcome, "Ran");

	assert_eq!(Resolve.Command, "Store::Service::Read");

	assert_eq!(Resolve.Gate, "service declared");

	let Contract = Steps
		.iter()
		.find(|Each| Each.Id == "Procedure/Substitute/contract")
		.expect("the contract step survives");

	assert_eq!(Contract.Outcome, "Refused");

	for Step in Steps.iter().skip(2) {
		assert_eq!(Step.Outcome, "Pending", "later steps stay pending");
	}
}

#[test]
fn settle_handler_digests_the_service_key() {
	let Handler = Substitute::Handler_For("settle").expect("settle handler");

	let Outcome = Handler(&Context()).expect("settle names its digest");

	assert_eq!(
		Outcome.Digest,
		Store::Model::Digest_Of("settle|terminalService@vs/terminal.ts")
	);

	assert_eq!(Outcome.Command, "Substitute::Settle");

	assert_eq!(Outcome.Gate, "Every_Settled_Step_Has_A_Receipt");
}

#[test]
fn verify_handler_reports_zero_diagnostics_without_a_store() {
	let Handler = Substitute::Handler_For("verify").expect("verify handler");

	let Outcome = Handler(&Context()).expect("verify without a store");

	assert_eq!(Outcome.Command, "Store::Check::Run");

	assert_eq!(Outcome.Gate, "0 diagnostics");
}

#[test]
fn every_substitute_hook_has_a_handler_arm() {
	let Source = include_str!("../Configuration/Source/Build/Substitute.rs");

	for Hook in Store::Procedure::Substitute_Handlers {
		assert!(
			Source.contains(&format!("\"{Hook}\"")),
			"the substitute runner has a handler arm for `{Hook}`"
		);

		assert!(
			Substitute::Handler_For(Hook).is_some(),
			"Handler_For resolves `{Hook}`"
		);
	}

	assert!(
		Substitute::Handler_For("retire").is_none(),
		"retire is terminal and has no handler"
	);

	assert!(
		Substitute::Handler_For("bogus").is_none(),
		"an unknown hook has no handler"
	);
}
