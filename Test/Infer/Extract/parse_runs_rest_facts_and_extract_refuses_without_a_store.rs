//! # Test::Infer::Extract::parse_runs_rest_facts_and_extract_refuses_without_a_store: Assert `parse` runs `Rest facts` and `extract` refuses without a store.

/// Assert `parse` runs `Rest facts` and `extract` refuses without a store.
#[test]
fn Fn() {

	let Plan = crate::Support::Planned::Fn();

	let Fixture = Infer::Contract::Context::Struct {
		Rest:String::from("/usr/bin/true"),
		..crate::Support::Context::Fn()
	};

	let (Steps, Outcome) = Infer::Pipeline::Run::Fn(&Plan, &Fixture);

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

use std::path::PathBuf;

use LibraryMaintain::Build::Driver::Infer;
