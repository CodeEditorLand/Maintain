//! # Test::Export::Cases::run_refuses_unknown_export_hook_by_name: Assert an unknown export hook is refused by name and kept as a `Refused` step.

/// Assert an unknown export hook is refused by name and kept as a
/// `Refused` step.
#[test]
fn Run_Refuses_Unknown_Export_Hook_By_Name() {

	let mut PlannedSteps = crate::Support::Planned::Fn();

	let mut Step = PlannedSteps.remove(0);

	Step.ID = String::from("Procedure/Export/widget");

	let Plan = vec![Step];

	let (Steps, Result) = Run(&Plan, &crate::Support::Context::Fn());

	assert_eq!(Steps.len(), Plan.len(), "the fold keeps every step");

	assert_eq!(
		Steps
			.iter()
			.find(|Each| Each.ID == "Procedure/Export/widget")
			.expect("the fabricated step survives")
			.Outcome,

		"Refused"
	);

	let Cause = Result.unwrap_err();

	assert_eq!(
		Cause, "unknown export hook: widget",

		"the refusal names the unknown hook, got: {Cause}"
	);
}

use LibraryMaintain::Build::Driver::Export::Pipeline::Run::Fn as Run;
