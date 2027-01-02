//! # Test::Infer::Plan::run_folds_scan_to_ran_and_refuses_parse_when_rest_fails: assert `scan` runs, a failing `Rest facts` refuses `parse` by name, and later steps stay pending

/// Assert `scan` runs, a failing `Rest facts` refuses `parse` by name, and
/// later steps stay pending.
#[test]
fn Run_Folds_Scan_To_Ran_And_Refuses_Parse_When_Rest_Fails() {
	let Plan = crate::Support::Planned::Fn();

	let Fixture = Infer::Contract::Context::ContractContextRowType {
		Rest: String::from("/usr/bin/false"),
		..crate::Support::Context::Fn()
	};

	let (Steps, Outcome) = Infer::Pipeline::Run::Fn(&Plan, &Fixture);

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

use LibraryMaintain::Build::Driver::Infer;
