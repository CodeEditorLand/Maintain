//! # Test::Watch::Report::WatchPruneRetiresStaleStageCheckpointsInOnePass: watch prune retires stale stage checkpoints in one pass.

/// Watch prune retires stale stage checkpoints in one pass.
#[test]
fn WatchPruneRetiresStaleStageCheckpointsInOnePass() {
	let _Serial = TestSupport::Serial::Fn();

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	let Temp = Temp_Root("prune-retired-stage");

	let _Cache = TestSupport::Environment::Cache::Fn(&Temp, true);

	let Root = &Temp;

	let Namespace = LibraryMaintain::Validate::Incremental::Namespace_For_Stage(
		"Maintain.Regenerate",
	);

	let Stale = "retired-stage-key";

	let Active = LibraryMaintain::Build::Pipeline::Stage::Enum::All()[0]
		.Checkpoint_Key()
		.to_string();

	let Stale_Identity =
		LibraryMaintain::Validate::Incremental::Identity_From_Digests(
			&Namespace,
			"Maintain.Regenerate",
			Stale,
			"input",
			"owner",
			"gen",
			"config",
		)
		.expect("stale identity");

	assert!(LibraryMaintain::Validate::Incremental::Record(
		Root,
		&Stale_Identity,
		"Maintain.Regenerate",
		Stale,
	));

	let Active_Identity =
		LibraryMaintain::Validate::Incremental::Identity_From_Digests(
			&Namespace,
			"Maintain.Regenerate",
			&Active,
			"input",
			"owner",
			"gen",
			"config",
		)
		.expect("active identity");

	assert!(LibraryMaintain::Validate::Incremental::Record(
		Root,
		&Active_Identity,
		"Maintain.Regenerate",
		&Active,
	));

	let Report = LibraryMaintain::Build::Watch::Prune_Verification_Cache::Fn(Root);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-regenerate"
			&& Each.Pruned >= 1
			&& Each.Kept >= 1
	}));

	let Entries = Hosted::Stage::Cache::Manager_Of(Root).Entries();

	assert!(!Entries.iter().any(|Each| {
		Each.Namespace == "maintain-regenerate" && Each.Name == Stale
	}));

	assert!(Entries.iter().any(|Each| {
		Each.Namespace == "maintain-regenerate" && Each.Name == Active
	}));

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	let _ = std::fs::remove_dir_all(&Temp);
}

use crate::Support::Temp_Root::Fn as Temp_Root;
