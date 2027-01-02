//! # Test::Watch::Cycle::UnchangedCycleSkipsImpactPersistAndVerificationPrune: an unchanged cycle skips impact persistence and verification prune.

/// An unchanged cycle skips impact persistence and verification prune.
#[test]
fn UnchangedCycleSkipsImpactPersistAndVerificationPrune() {
	let _Serial = TestSupport::Serial::Fn();

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	let Temp = Temp_Root("unchanged-cycle");

	let _Cache = TestSupport::Environment::Cache::Fn(&Temp, true);

	let Root = Repo_Root();

	let Plan =
		Map(&Root, &Batch::From_Paths(&Root, &[])).expect("unchanged plan");

	assert!(Plan.Is_Unchanged());

	assert!(!Plan.Bypasses_Cache());

	assert_eq!(
		LibraryMaintain::Build::Watch::Invalidate_Plan::Fn(&Temp, &Plan, false),
		0
	);

	assert!(
		LibraryMaintain::Build::Watch::Prune_Plan::Fn(&Temp, &Plan, false)
			.is_none()
	);

	let Report = LibraryMaintain::Build::Watch::Run::Fn(&Temp, &Plan, false)
		.expect("unchanged run");

	assert!(Report.Passed);

	assert!(!Report.Dry_Run);

	assert_eq!(Report.Stages, 0);

	assert!(Report.Pipeline.is_none());

	assert!(Report.Verification.is_empty());

	assert!(Report.Verification_Prune.is_none());

	assert!(Report.Impact.is_none());

	assert!(Report.Shard_Provenance.is_none());

	assert!(Report.Certificate_Outcomes.is_none());

	assert!(LibraryMaintain::Validate::Incremental::Last_Prune().is_none());

	assert!(
		!Hosted::Stage::Read()
			.iter()
			.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
	);

	let Entries = Hosted::Stage::Cache::Manager_Of(&Temp).Entries();

	assert!(!Entries.iter().any(|Each| Each.Namespace == "maintain-impact"));

	let _ = std::fs::remove_dir_all(&Temp);
}

use LibraryMaintain::Build::Watch::{Batch::Struct as Batch, Map::Fn as Map};

use crate::Support::Repo_Root::Fn as Repo_Root;
use crate::Support::Temp_Root::Fn as Temp_Root;
