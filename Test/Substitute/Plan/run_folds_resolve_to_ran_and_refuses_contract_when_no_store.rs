//! # Test::Substitute::Plan::run_folds_resolve_to_ran_and_refuses_contract_when_no_store: assert `Run` marks `resolve` `Ran`, refuses `contract` by name without a store and leaves later steps `Pending`

/// Assert `Run` marks `resolve` `Ran`, refuses `contract` by name without a
/// store and leaves later steps `Pending`.
#[test]
fn Run_Folds_Resolve_To_Ran_And_Refuses_Contract_When_No_Store() {
	let Plan = crate::Support::Planned::Fn();

	let (Steps, Outcome) =
		Substitute::Pipeline::Run::Fn(&Plan, &crate::Support::Context::Fn());

	let Cause = Outcome.expect_err("the store is absent at contract");

	assert!(
		Cause.contains("contract refused"),
		"the refusal names the contract cause, got: {Cause}"
	);

	let Resolve = Steps
		.iter()
		.find(|Each| Each.ID == "Procedure/Substitute/resolve")
		.expect("the resolve step survives");

	assert_eq!(Resolve.Outcome, "Ran");

	assert_eq!(Resolve.Command, "Store::Contract::Service::Read");

	assert_eq!(Resolve.Gate, "service declared");

	assert_eq!(
		Steps
			.iter()
			.find(|Each| Each.ID == "Procedure/Substitute/contract")
			.expect("the contract step survives")
			.Outcome,
		"Refused"
	);

	for Step in Steps.iter().skip(2) {
		assert_eq!(Step.Outcome, "Pending", "later steps stay pending");
	}
}

use LibraryMaintain::Build::Driver::Substitute;
