//! # Build::Package::Tests::Cache::Prune::Package_Cache_Prune_Preserves_Manifest_Checksum_Reuse: prune preserves manifest checksum reuse

/// Prune preserves manifest checksum reuse.
#[test]
fn Package_Cache_Prune_Preserves_Manifest_Checksum_Reuse() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("package-gc-reuse");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-reuse");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	let First = First.expect("first");

	assert!(First.Verification.Verified);

	let Manifest_Path = Package_Root.join("BUILD.json");

	let Sums_Path = Package_Root.join("SHA256SUMS.txt");

	let Manifest_Bytes = std::fs::read(&Manifest_Path).expect("read manifest");

	let Sums_Bytes = std::fs::read(&Sums_Path).expect("read sums");

	let Manifest_Modified = std::fs::metadata(&Manifest_Path)
		.expect("manifest metadata")
		.modified()
		.expect("manifest modified");

	let Sums_Modified = std::fs::metadata(&Sums_Path)
		.expect("sums metadata")
		.modified()
		.expect("sums modified");

	// Evict both package markers; manifest and checksum outputs stay untouched.
	let Report = Cache::Prune(
		&Land,
		Some(&[String::from("C:/elsewhere/other-package")]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	// The next stage rebuilds the markers but reuses BUILD.json and
	// SHA256SUMS.txt bytes (including Created_At) through write-if-changed.
	let (Second, Copy, Stage_Decision) =
		Stage::Stage_Source_With_Decisions(&Source, &Plan);

	let Second = Second.expect("second");

	assert!(Second.Verification.Verified);

	assert_eq!(Copy.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Stage_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert_eq!(Second.Manifest.Created_At, First.Manifest.Created_At);

	assert_eq!(Second.Manifest_SHA256, First.Manifest_SHA256);

	assert_eq!(Second.Sums_SHA256, First.Sums_SHA256);

	assert_eq!(
		std::fs::read(&Manifest_Path).expect("read reused manifest"),
		Manifest_Bytes
	);

	assert_eq!(
		std::fs::read(&Sums_Path).expect("read reused sums"),
		Sums_Bytes
	);

	assert_eq!(
		std::fs::metadata(&Manifest_Path)
			.expect("manifest metadata")
			.modified()
			.expect("manifest modified"),
		Manifest_Modified
	);

	assert_eq!(
		std::fs::metadata(&Sums_Path)
			.expect("sums metadata")
			.modified()
			.expect("sums modified"),
		Sums_Modified
	);
}

use std::path::PathBuf;

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
