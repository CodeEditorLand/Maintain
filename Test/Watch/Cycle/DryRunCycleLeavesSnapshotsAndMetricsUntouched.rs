//! # Test::Watch::Cycle::DryRunCycleLeavesSnapshotsAndMetricsUntouched: a dry run cycle leaves snapshots and metrics untouched.

/// A dry run cycle leaves snapshots and metrics untouched.
#[test]
fn DryRunCycleLeavesSnapshotsAndMetricsUntouched() {
	let _Serial = TestSupport::Serial::Fn();

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	let Temp = Temp_Root("dry-cycle-prune");

	let _Cache = TestSupport::Environment::Cache::Fn(&Temp, true);

	let Root = Repo_Root();

	let Plan = Gate_Plan(&Root);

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

	let Seeded_Validate = LibraryMaintain::Validate::Incremental::Last_Prune()
		.expect("seeded validate prune");

	let Seeded_Package = LibraryMaintain::Build::Package::Cache::Last_Prune()
		.expect("seeded package prune");

	let Report = LibraryMaintain::Build::Watch::Run::Fn(&Temp, &Plan, true)
		.expect("dry run");

	assert!(Report.Dry_Run);

	assert_eq!(Report.Stages, Plan.Stages.len());

	assert!(Report.Pipeline.is_none());

	assert!(Report.Verification_Prune.is_none());

	assert!(Report.Impact.is_none());

	assert!(Report.Shard_Provenance.is_none());

	assert!(Report.Certificate_Outcomes.is_none());

	assert_eq!(
		LibraryMaintain::Validate::Incremental::Last_Prune(),
		Some(Seeded_Validate)
	);

	assert_eq!(
		LibraryMaintain::Build::Package::Cache::Last_Prune(),
		Some(Seeded_Package)
	);

	assert!(
		LibraryMaintain::Performance::Metrics::Store::Report::Read(&Temp)
			.expect("read metrics")
			.is_none()
	);

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	let _ = std::fs::remove_dir_all(&Temp);
}

use crate::Support::Gate_Plan::Fn as Gate_Plan;
use crate::Support::Repo_Root::Fn as Repo_Root;
use crate::Support::Temp_Root::Fn as Temp_Root;
