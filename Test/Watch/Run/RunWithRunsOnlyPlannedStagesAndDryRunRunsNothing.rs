//! # Test::Watch::Run::RunWithRunsOnlyPlannedStagesAndDryRunRunsNothing: Run_With runs only planned stages and a dry run invokes nothing.

/// Run_With runs only planned stages and a dry run invokes nothing.
#[test]
fn RunWithRunsOnlyPlannedStagesAndDryRunRunsNothing() {
	let Root = Repo_Root();

	let Plan = Gate_Plan(&Root);

	let Called = Cell::new(false);

	let Dry = Run_With(
		&Root,
		&Plan,
		true,
		|_| {
			Called.set(true);

			Ok(None)
		},
		|_| {
			Called.set(true);

			Vec::new()
		},
		|_| {
			Called.set(true);

			Ok(LibraryMaintain::Test::Impact::Summary::default())
		},
	)
	.expect("dry run");

	assert!(!Called.get());

	assert!(Dry.Dry_Run);

	assert_eq!(Dry.Stages, 3);

	let Temp = Temp_Root("run");

	let mut Ran_Stages: Vec<Vec<String>> = Vec::new();

	let Report = Run_With(
		&Temp,
		&Plan,
		false,
		|Stages| {
			Ran_Stages.push(
				Stages.iter().map(|Each| Each.ID().to_string()).collect(),
			);

			Ok(None)
		},
		|_| {
			vec![LibraryMaintain::Gate::Outcome::GateOutcomeRow {
				Name: String::from("gate"),

				Passed: true,

				Detail: String::from("ok"),
			}]
		},
		|Tests| {
			Ok(LibraryMaintain::Test::Impact::Summary {
				Selected: Tests.Suites.len(),

				Passed: Tests.Suites.len(),

				Cached: 0,

				Failed: 0,
			})
		},
	)
	.expect("run");

	let _ = std::fs::remove_dir_all(&Temp);

	assert!(Report.Passed);

	assert_eq!(
		Ran_Stages[0],
		vec![
			String::from("gate"),
			String::from("implementation"),
			String::from("manual"),
		]
	);

	let Busy_Temp = Temp_Root("busy");

	let Held = LibraryMaintain::Build::Transaction::Lock::Fn(&Busy_Temp)
		.expect("hold temp lock");

	let Called = Cell::new(false);

	let Refused = Run_With(
		&Busy_Temp,
		&Plan,
		false,
		|_| {
			Called.set(true);

			Ok(None)
		},
		|_| {
			Called.set(true);

			Vec::new()
		},
		|_| {
			Called.set(true);

			Ok(LibraryMaintain::Test::Impact::Summary::default())
		},
	);

	drop(Held);

	let _ = std::fs::remove_dir_all(&Busy_Temp);

	assert!(Refused.is_err());

	assert!(!Called.get());
}

use std::cell::Cell;

use LibraryMaintain::Build::Watch::Run_With::Fn as Run_With;

use crate::Support::Gate_Plan::Fn as Gate_Plan;
use crate::Support::Repo_Root::Fn as Repo_Root;
use crate::Support::Temp_Root::Fn as Temp_Root;
