//! # Test::Export::Cases::every_export_hook_has_a_handler_arm: Assert every declared export hook resolves to a handler and a one-step plan reaches that handler through the runner, while `retire` and an unknown hook have none.

use LibraryMaintain::Build::Driver::Export::Pipeline::Handler_For::Fn as Handler_For;
use LibraryMaintain::Build::Driver::Export::Pipeline::Run::Fn as Run;

/// Assert every declared export hook resolves to a handler and a one-step
/// plan reaches that handler through the runner, while `retire` and an
/// unknown hook have none.
#[test]
fn Fn() {
	let Plan = crate::Support::Planned::Fn();

	let (Fixture, Root) = crate::Support::DispatchContext::Fn();

	for &Hook in Store::Workflow::Procedure::Export_Handlers::Const {
		assert!(
			Handler_For(Hook).is_some(),
			"Handler_For resolves `{Hook}`"
		);

		let Step = Plan
			.iter()
			.find(|Each| Each.ID.rsplit('/').next() == Some(Hook))
			.unwrap_or_else(|| panic!("the plan has a step for `{Hook}`"))
			.clone();

		let (Steps, Outcome) = Run(&[Step], &Fixture);

		if let Err(Cause) = &Outcome {
			assert!(
				!Cause.contains(&format!("unknown export hook: {Hook}")),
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
		Handler_For("retire").is_none(),
		"retire is terminal and has no handler"
	);

	assert!(
		Handler_For("bogus").is_none(),
		"an unknown hook has no handler"
	);

	let _ = std::fs::remove_dir_all(&Root);
}
