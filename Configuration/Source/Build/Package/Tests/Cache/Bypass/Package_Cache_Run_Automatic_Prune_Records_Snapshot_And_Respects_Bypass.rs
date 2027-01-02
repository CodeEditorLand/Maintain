//! # Build::Package::Tests::Cache::Bypass::Package_Cache_Run_Automatic_Prune_Records_Snapshot_And_Respects_Bypass: automatic prune records its snapshot and respects the bypass scope

/// Automatic prune records its snapshot and respects the bypass scope.
#[test]
fn Package_Cache_Run_Automatic_Prune_Records_Snapshot_And_Respects_Bypass() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-auto-prune");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-auto-prune");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert!(Cache::Last_Prune().is_none());

	// The automatic hook called by Stage_Package runs the bounded prune and
	// records a fresh Last_Prune snapshot (Scanned 2 / Kept 2).
	Stage::Run_Automatic_Prune(&Land);

	let Report = Cache::Last_Prune().expect("automatic prune snapshot");

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Kept, 2);

	assert_eq!(Report.Pruned, 0);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// A full/release/forced bypass scope skips the automatic prune entirely and
	// leaves no fresh snapshot.
	Cache::Clear_Last_Prune();

	{
		let _Outer = crate::Validate::Incremental::Bypass_Scope::Enter();

		{
			let _Inner = crate::Validate::Incremental::Bypass_Scope::Enter();

			Stage::Run_Automatic_Prune(&Land);

			assert!(Cache::Last_Prune().is_none());
		}

		// Leaving the inner scope keeps bypass active at depth 1.
		Stage::Run_Automatic_Prune(&Land);

		assert!(Cache::Last_Prune().is_none());

		assert_eq!(Package_Cache_Entries(&Land).len(), 2);
	}

	assert_eq!(Stage::Automatic_Prune_Active(), Hosted::Cache::Enabled::Fn());

	Cache::Reset_Prune_State();
}

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
