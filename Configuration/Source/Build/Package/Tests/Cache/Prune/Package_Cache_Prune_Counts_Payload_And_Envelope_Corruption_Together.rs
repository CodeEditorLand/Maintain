//! # Build::Package::Tests::Cache::Prune::Package_Cache_Prune_Counts_Payload_And_Envelope_Corruption_Together: prune counts payload and envelope corruption together

/// Prune counts payload and envelope corruption together.
#[test]
fn Package_Cache_Prune_Counts_Payload_And_Envelope_Corruption_Together() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-corrupt-both");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-corrupt-both");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Payload_Key = Entries[0].Key().expect("payload key");

	Manager
		.Write(&Payload_Key, &serde_json::json!({"Schema":"corrupt"}))
		.expect("write corrupt payload");

	let Envelope_Key = Entries[1].Key().expect("envelope key");

	let Envelope_Path = Manager.Root().join(Envelope_Key.Relative_Path());

	std::fs::write(&Envelope_Path, b"not-a-json-envelope")
		.expect("corrupt envelope");

	// Payload corruption is counted in Scanned/Corrupt and evicted through the
	// dead-row pass; envelope corruption is removed by the shared manager
	// collection and counted in Corrupt without inflating Kept.
	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 1);

	assert_eq!(Report.Corrupt, 2);

	assert_eq!(Report.Pruned, 0);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Reclaimed_Bytes > 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	Cache::Reset_Prune_State();
}

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
