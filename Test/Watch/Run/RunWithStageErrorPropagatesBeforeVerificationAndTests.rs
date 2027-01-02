//! # Test::Watch::Run::RunWithStageErrorPropagatesBeforeVerificationAndTests: Run_With stage error propagates before verification and tests.

/// Run_With stage error propagates before verification and tests.
#[test]
fn RunWithStageErrorPropagatesBeforeVerificationAndTests() {
	let Root = Repo_Root();

	let Plan = Gate_Plan(&Root);

	let Temp = Temp_Root("stage-error");

	let Verification_Called = Cell::new(false);

	let Test_Called = Cell::new(false);

	let Refused = Run_With(
		&Temp,
		&Plan,
		false,
		|_| Err(String::from("stage boom")),
		|_| {
			Verification_Called.set(true);

			Vec::new()
		},
		|_| {
			Test_Called.set(true);

			Ok(LibraryMaintain::Test::Impact::Summary::default())
		},
	);

	let _ = std::fs::remove_dir_all(&Temp);

	let Why = Refused.expect_err("stage error must propagate");

	assert!(Why.contains("stage boom"));

	assert!(!Verification_Called.get());

	assert!(!Test_Called.get());
}

use std::cell::Cell;

use LibraryMaintain::Build::Watch::Run_With::Fn as Run_With;

use crate::Support::Gate_Plan::Fn as Gate_Plan;
use crate::Support::Repo_Root::Fn as Repo_Root;
use crate::Support::Temp_Root::Fn as Temp_Root;
