//! # Build::Package::Tests::Cache::Prune::Package_Cache_Prunes_Stale_Corrupt_And_Excess_Entries: prune removes stale, corrupt and excess package cache entries

/// Prune removes stale, corrupt and excess package cache entries.
#[test]
fn Package_Cache_Prunes_Stale_Corrupt_And_Excess_Entries() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("package-gc");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Kept, 2);

	assert_eq!(Report.Pruned, 0);

	assert_eq!(Report.Corrupt, 0);

	// Keep excludes both package markers and reclaims entry bytes.
	let Report = Cache::Prune(
		&Land,
		Some(&[String::from("C:/elsewhere/other-package")]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Report.Pruned, 2);

	assert!(Report.Reclaimed_Bytes > 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	// Stage re-records fresh verified markers.
	let (Again, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Again.expect("again").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// A corrupt marker payload is detected and evicted; the next stage heals.
	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Corrupt_Key = Entries[0].Key().expect("entry key");

	Manager
		.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
		.expect("write corrupt payload");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert!(Report.Corrupt >= 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let (Recovered, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Recovered.expect("recovered").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert!(matches!(
		Manager.Read::<Hosted::Stage::Cache::Marker>(&Corrupt_Key),
		Hosted::Cache::Manager::Read::Hit(_)
	));

	// A corrupt envelope file is removed by the shared manager collection.
	let Entries = Package_Cache_Entries(&Land);

	let Key = Entries[0].Key().expect("entry key");

	let Entry_Path = Manager.Root().join(Key.Relative_Path());

	std::fs::write(&Entry_Path, b"not-a-json-envelope")
		.expect("corrupt envelope");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert!(Report.Corrupt >= 1);

	assert!(Report.Reclaimed_Bytes > 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let (Healed, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Healed.expect("healed").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// Removed package outputs make both markers stale and prunable.
	std::fs::remove_dir_all(Package_Root.join("app")).expect("remove app");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	let (Rebuilt, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Rebuilt.expect("rebuilt").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let A_Names: Vec<String> = Package_Cache_Entries(&Land)
		.iter()
		.map(|Entry| Entry.Name.clone())
		.collect();

	assert_eq!(A_Names.len(), 2);

	// A second package root plus the bounded cap keeps the newest entries.
	let Package_Root_B = Land.join("built/package-gc-b");

	let Source_B = Package_Source {
		Package_Root: Package_Root_B.display().to_string(),

		App_Root: Package_Root_B.join("app").display().to_string(),

		..Source.clone()
	};

	let (Second, ..) = Stage::Stage_Source_With_Decisions(&Source_B, &Plan);

	assert!(Second.expect("second package").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 4);

	// Age the first package root's markers so the bounded cap deterministically
	// evicts the oldest entries and keeps the second root's newer markers.
	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	for Entry in Package_Cache_Entries(&Land) {
		if A_Names.iter().any(|Name| Name == &Entry.Name) {
			let Key = Entry.Key().expect("first root key");

			Manager
				.Write_At(&Key, &Entry.Payload, 1)
				.expect("age first root marker");
		}
	}

	let Uncapped = Cache::Prune(&Land, None, 0);

	assert_eq!(Uncapped.Pruned, 0);

	assert_eq!(Uncapped.Kept, 4);

	assert_eq!(Package_Cache_Entries(&Land).len(), 4);

	let Report = Cache::Prune(&Land, None, 2);

	assert_eq!(Report.Pruned, 2);

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 2);

	assert!(
		Remaining
			.iter()
			.all(|Entry| !A_Names.iter().any(|Name| Name == &Entry.Name))
	);

	// Tie-breaking is deterministic when Updated timestamps are equal: the cap
	// sorts by namespace/name and keeps the later namespace rows.
	let (A_Again, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(A_Again.expect("a again").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 4);

	for Entry in Package_Cache_Entries(&Land) {
		let Key = Entry.Key().expect("tie key");

		Manager.Write_At(&Key, &Entry.Payload, 1).expect("tie timestamp");
	}

	let Report = Cache::Prune(&Land, None, 2);

	assert_eq!(Report.Pruned, 2);

	let Tied = Package_Cache_Entries(&Land);

	assert_eq!(Tied.len(), 2);

	assert!(Tied.iter().all(|Entry| Entry.Namespace == Cache::Stage_Namespace));

	// A cap equal to the surviving entry count is a no-op.
	let Exact = Cache::Prune(&Land, None, 2);

	assert_eq!(Exact.Pruned, 0);

	assert_eq!(Exact.Kept, 2);

	assert_eq!(Exact.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);
}

use std::path::PathBuf;

use crate::Build::Package::{Cache, Schema::{Package_Source}, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
