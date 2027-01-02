//! # Test::Watch::Run::RunWithUnchangedPlanSkipsLockAndExecutors: Run_With unchanged plan skips the lock and executors.

/// Run_With unchanged plan skips the lock and executors.
#[test]
fn RunWithUnchangedPlanSkipsLockAndExecutors() {
	let Root = Repo_Root();

	let Plan =
		Map(&Root, &Batch::From_Paths(&Root, &[])).expect("unchanged plan");

	assert!(Plan.Is_Unchanged());

	let Temp = Temp_Root("run-with-unchanged");

	let Held = LibraryMaintain::Build::Transaction::Lock::Fn(&Temp)
		.expect("hold temp lock");

	let Called = Cell::new(false);

	let Report = Run_With(
		&Temp,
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
	)
	.expect("unchanged run with lock held");

	drop(Held);

	let _ = std::fs::remove_dir_all(&Temp);

	assert!(!Called.get());

	assert!(!Report.Dry_Run);

	assert!(Report.Passed);

	assert_eq!(Report.Stages, 0);

	assert!(Report.Pipeline.is_none());

	assert!(Report.Verification.is_empty());

	assert!(Report.Verification_Prune.is_none());

	assert!(Report.Impact.is_none());

	assert!(Report.Shard_Provenance.is_none());

	assert!(Report.Certificate_Outcomes.is_none());

	assert_eq!(Report.Tests, LibraryMaintain::Test::Impact::Summary::default());
}

use std::cell::Cell;

use LibraryMaintain::Build::Watch::{Batch::Struct as Batch, Map::Fn as Map, Run_With::Fn as Run_With};

use crate::Support::Repo_Root::Fn as Repo_Root;
use crate::Support::Temp_Root::Fn as Temp_Root;
