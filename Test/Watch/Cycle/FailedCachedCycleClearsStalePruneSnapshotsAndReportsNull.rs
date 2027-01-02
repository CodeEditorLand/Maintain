//! # Test::Watch::Cycle::FailedCachedCycleClearsStalePruneSnapshotsAndReportsNull: a failed cached cycle clears stale prune snapshots and reports null.

/// A failed cached cycle clears stale prune snapshots and reports null.
#[test]
fn FailedCachedCycleClearsStalePruneSnapshotsAndReportsNull() {
	let _Serial = TestSupport::Serial::Fn();

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	let Temp = Temp_Root("failed-cycle-prune");

	let _Cache = TestSupport::Environment::Cache::Fn(&Temp, true);

	let Root = Repo_Root();

	let mut Plan = Gate_Plan(&Root);

	Plan.Tests = LibraryMaintain::Test::Impact::Plan {
		Mode: LibraryMaintain::Test::Impact::Mode::Selected,

		Changed: Plan.Changed.clone(),

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	assert!(!Plan.Is_Unchanged());

	assert!(!Plan.Bypasses_Cache());

	let _ = LibraryMaintain::Validate::Incremental::Prune_Except(
		&Temp,
		&[],
		None,
		LibraryMaintain::Validate::Incremental::Maximum_Entries,
	);

	let _ = LibraryMaintain::Build::Package::Cache::Prune(
		&Temp,
		None,
		LibraryMaintain::Build::Package::Cache::Maximum_Entries,
	);

	assert!(LibraryMaintain::Validate::Incremental::Last_Prune().is_some());

	assert!(LibraryMaintain::Build::Package::Cache::Last_Prune().is_some());

	let Held = LibraryMaintain::Build::Transaction::Lock::Fn(&Temp)
		.expect("hold temp lock");

	let Refused = LibraryMaintain::Build::Watch::Run::Fn(&Temp, &Plan, false);

	drop(Held);

	assert!(Refused.is_err());

	assert!(LibraryMaintain::Validate::Incremental::Last_Prune().is_none());

	assert!(LibraryMaintain::Build::Package::Cache::Last_Prune().is_none());

	let Stored =
		LibraryMaintain::Performance::Metrics::Store::Report::Read(&Temp)
			.expect("read metrics")
			.expect("stored failed metrics");

	assert!(Stored.Verification_Prune.is_none());

	assert!(Stored.Package_Prune.is_none());

	let Repopulated =
		LibraryMaintain::Build::Watch::Prune_Plan::Fn(&Temp, &Plan, false)
			.expect("cached prune report");

	assert_eq!(
		LibraryMaintain::Validate::Incremental::Last_Prune()
			.expect("repopulated prune snapshot"),
		Repopulated
	);

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	let _ = std::fs::remove_dir_all(&Temp);
}

use crate::Support::Gate_Plan::Fn as Gate_Plan;
use crate::Support::Repo_Root::Fn as Repo_Root;
use crate::Support::Temp_Root::Fn as Temp_Root;
