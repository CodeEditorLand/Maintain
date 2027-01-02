//! # Build::Package::Tests::Cache::Recovery::Package_Cache_Tampered_Outputs_Pruned_And_Healed: tampered package outputs are pruned and healed

/// Tampered package outputs are pruned and healed.
#[test]
fn Package_Cache_Tampered_Outputs_Pruned_And_Healed() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("package-gc-tamper");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-tamper");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// Tampered BUILD.json makes the full-stage marker stale; the copy marker
	// stays valid (app dir present) and the next stage rewrites and verifies.
	let Manifest = Package_Root.join("BUILD.json");

	let Original = std::fs::read(&Manifest).expect("read manifest");

	let mut Tampered = Original.clone();

	Tampered.extend_from_slice(b"\n");

	std::fs::write(&Manifest, &Tampered).expect("tamper manifest");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Corrupt, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let (Manifest_Healed, ..) =
		Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Manifest_Healed.expect("manifest healed").Verification.Verified);

	assert_eq!(
		std::fs::read(&Manifest).expect("read healed manifest"),
		Original
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// Tampered SHA256SUMS.txt makes the full-stage marker stale too.
	let Sums = Package_Root.join("SHA256SUMS.txt");

	let Original_Sums = std::fs::read(&Sums).expect("read sums");

	let mut Tampered_Sums = Original_Sums.clone();

	Tampered_Sums.extend_from_slice(b"\n");

	std::fs::write(&Sums, &Tampered_Sums).expect("tamper sums");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let (Sums_Healed, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Sums_Healed.expect("sums healed").Verification.Verified);

	assert_eq!(std::fs::read(&Sums).expect("read healed sums"), Original_Sums);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// A missing SHA256SUMS.txt also makes the full-stage marker stale; the next
	// stage restores the original checksum bytes and verifies.
	std::fs::remove_file(&Sums).expect("remove sums");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let (Sums_Restored, ..) =
		Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Sums_Restored.expect("sums restored").Verification.Verified);

	assert_eq!(
		std::fs::read(&Sums).expect("read restored sums"),
		Original_Sums
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// A missing BUILD.json also makes the full-stage marker stale; the next
	// stage recreates the manifest/checksum files and verifies.
	std::fs::remove_file(&Manifest).expect("remove manifest");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let Manifest_Restored = Stage::Stage_Source_With_Decisions(&Source, &Plan)
		.0
		.expect("manifest restored");

	assert!(Manifest_Restored.Verification.Verified);

	assert!(Manifest.is_file());

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// A tampered app file is repaired by the next stage: the copy probe sees
	// the changed tree digest and misses; the restored app then matches the
	// recorded full-stage digest, so both markers remain valid and fresh.
	let App_File = Package_Root.join("app").join("Favicon").join("favicon.ico");

	let Original_Icon = std::fs::read(&App_File).expect("read app file");

	std::fs::write(&App_File, b"tampered-icon").expect("tamper app file");

	let (App_Healed, Copy, _Stage) =
		Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(App_Healed.expect("app healed").Verification.Verified);

	assert_eq!(
		std::fs::read(&App_File).expect("read healed app file"),
		Original_Icon
	);

	assert_eq!(Copy.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);
}

use std::path::PathBuf;

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
