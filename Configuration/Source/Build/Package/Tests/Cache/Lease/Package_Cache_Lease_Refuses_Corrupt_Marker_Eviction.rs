//! # Build::Package::Tests::Cache::Lease::Package_Cache_Lease_Refuses_Corrupt_Marker_Eviction: a held lease refuses eviction of a corrupt marker

/// A held lease refuses eviction of a corrupt marker.
#[test]
fn Package_Cache_Lease_Refuses_Corrupt_Marker_Eviction() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-corrupt-lease");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-corrupt-lease");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Corrupt_Key = Entries[0].Key().expect("corrupt key");

	Manager
		.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
		.expect("write corrupt payload");

	let Lease = Manager.Lease(&Corrupt_Key).expect("slot lease");

	// A leased corrupt payload is counted as Corrupt but its refused eviction
	// is reported as Failed; the valid marker is kept.
	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Corrupt, 1);

	assert_eq!(Report.Failed, 1);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert_eq!(Cache::Last_Prune(), Some(Report));

	drop(Lease);

	// After the lease is released the corrupt marker is evicted cleanly.
	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Corrupt, 1);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	Cache::Reset_Prune_State();
}

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
