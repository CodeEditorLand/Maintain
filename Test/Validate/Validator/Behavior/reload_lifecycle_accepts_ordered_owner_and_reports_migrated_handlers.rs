//! # Test::Validate::Validator::Behavior::reload_lifecycle_accepts_ordered_owner_and_reports_migrated_handlers: Reload lifecycle accepts ordered owner and reports migrated handlers.

/// Reload lifecycle accepts ordered owner and reports migrated handlers.
#[test]
fn reload_lifecycle_accepts_ordered_owner_and_reports_migrated_handlers() {

	use Check::Reload_Lifecycle::Run;

	let Fixture = Scratch("reload-lifecycle-accept");

	Write_Lifecycle_Fixture(&Fixture);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Options);

	assert_eq!(Outcome.Counts().Error, 0, "{:?}", Outcome.Results);

	assert_eq!(Outcome.Counts().Warning, 0, "{:?}", Outcome.Results);

	for Check_Name in [
		"phase-order",

		"state-machine-proofs",

		"hard-kill-order",

		"launch-release",

		"window-reload",
	] {
		assert!(
			Outcome.Results.iter().any(|Each| {
				Each.Check == Check_Name && Each.Level == Report::Level::Pass
			}),

			"missing pass `{Check_Name}`: {:?}",

			Outcome.Results
		);
	}

	assert_eq!(
		Outcome
			.Results
			.iter()
			.filter(|Each| {
				Each.Check == "flow-module" && Each.Level == Report::Level::Pass
			})
			.count(),

		4
	);

	assert_eq!(
		Outcome
			.Results
			.iter()
			.filter(|Each| {
				Each.Check == "flow" && Each.Level == Report::Level::Pass
			})
			.count(),

		5
	);

	assert_eq!(
		Outcome
			.Results
			.iter()
			.filter(|Each| {
				Each.Check == "handler-migration"
					&& Each.Level == Report::Level::Pass
			})
			.count(),

		4
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Lifecycle_Fixture::Fn as Write_Lifecycle_Fixture;
