//! # Test::Watch::Run::RunWithFailedVerificationStopsBeforeTestsAndReportsFailure: Run_With failed verification stops before tests and reports failure.

/// Run_With failed verification stops before tests and reports failure.
#[test]
fn RunWithFailedVerificationStopsBeforeTestsAndReportsFailure() {
	let Root = Repo_Root();

	let Plan = Gate_Plan(&Root);

	let Temp = Temp_Root("verification-failure");

	let Test_Called = Cell::new(false);

	let Report = Run_With(
		&Temp,
		&Plan,
		false,
		|Stages| {
			assert_eq!(Stages.len(), 3);

			Ok(None)
		},
		|_| {
			vec![LibraryMaintain::Gate::Outcome::GateOutcomeRow {
				Name: String::from("gate"),

				Passed: false,

				Detail: String::from("failed"),
			}]
		},
		|_| {
			Test_Called.set(true);

			Ok(LibraryMaintain::Test::Impact::Summary::default())
		},
	)
	.expect("run with failed verification");

	let _ = std::fs::remove_dir_all(&Temp);

	assert!(!Report.Passed);

	assert_eq!(Report.Stages, 3);

	assert!(!Test_Called.get());

	assert_eq!(Report.Verification.len(), 1);

	assert!(!Report.Verification[0].Passed);

	assert_eq!(Report.Tests, LibraryMaintain::Test::Impact::Summary::default());
}

use std::cell::Cell;

use LibraryMaintain::Build::Watch::Run_With::Fn as Run_With;

use crate::Support::Gate_Plan::Fn as Gate_Plan;
use crate::Support::Repo_Root::Fn as Repo_Root;
use crate::Support::Temp_Root::Fn as Temp_Root;
