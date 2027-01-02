//! # Test::Watch::Run::RunWithTestErrorPropagatesAfterVerification: Run_With test error propagates after verification.

/// Run_With test error propagates after verification.
#[test]
fn RunWithTestErrorPropagatesAfterVerification() {
	let Root = Repo_Root();

	let Plan = Gate_Plan(&Root);

	let Temp = Temp_Root("test-error");

	let Verification_Called = Cell::new(false);

	let Refused = Run_With(
		&Temp,
		&Plan,
		false,
		|_| Ok(None),
		|_| {
			Verification_Called.set(true);

			Vec::new()
		},
		|_| Err(String::from("test boom")),
	);

	let _ = std::fs::remove_dir_all(&Temp);

	let Why = Refused.expect_err("test error must propagate");

	assert!(Why.contains("test boom"));

	assert!(Verification_Called.get());
}

use std::cell::Cell;

use LibraryMaintain::Build::Watch::Run_With::Fn as Run_With;

use crate::Support::Gate_Plan::Fn as Gate_Plan;
use crate::Support::Repo_Root::Fn as Repo_Root;
use crate::Support::Temp_Root::Fn as Temp_Root;
