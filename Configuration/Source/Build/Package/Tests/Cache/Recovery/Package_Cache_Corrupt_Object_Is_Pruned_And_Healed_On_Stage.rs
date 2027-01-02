//! # Build::Package::Tests::Cache::Recovery::Package_Cache_Corrupt_Object_Is_Pruned_And_Healed_On_Stage: a corrupt cache object is pruned and healed by the next stage

/// A corrupt cache object is pruned and healed by the next stage.
#[test]
fn Package_Cache_Corrupt_Object_Is_Pruned_And_Healed_On_Stage() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("package-gc-object");

	let (mut Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-object");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let Package_Root = Land.join("built/package-gc-object");

	Source.Package_Root = Package_Root.display().to_string();

	Source.App_Root = Package_Root.join("app").display().to_string();

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	// Relative and backslash Keep paths normalize to the active package root.
	let Kept_Relative = Cache::Prune(
		&Land,
		Some(&[String::from("./built/package-gc-object")]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Kept_Relative.Kept, 2);

	assert_eq!(Kept_Relative.Pruned, 0);

	let Kept_Backslash = Cache::Prune(
		&Land,
		Some(&[String::from(r".\built\package-gc-object")]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Kept_Backslash.Kept, 2);

	assert_eq!(Kept_Backslash.Pruned, 0);

	// Whitespace and a trailing slash still normalize to the active root.
	let Kept_Spaced = Cache::Prune(
		&Land,
		Some(&[format!("  {}/  ", Source.Package_Root)]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Kept_Spaced.Kept, 2);

	assert_eq!(Kept_Spaced.Pruned, 0);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Stage_Entry = Entries
		.iter()
		.find(|Entry| Entry.Namespace == Cache::Stage_Namespace)
		.expect("stage marker");

	let Marker = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
		Stage_Entry.Payload.clone(),
	)
	.expect("stage marker payload");

	let Manifest_Output = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At.ends_with("BUILD.json"))
		.expect("manifest output");

	let Digest = Manifest_Output.Digest.clone();

	let Object = Hosted::Stage::Cache::Object_Path(&Manager, &Digest)
		.expect("manifest object path");

	assert!(Object.is_file(), "manifest object stored inside Land root");

	std::fs::write(&Object, b"corrupt-object").expect("corrupt object");

	// Age the unreferenced corrupt object past the shared temp/object grace so
	// the prune pass sweeps it instead of leaving it for a later collection.
	let Old =
		std::time::SystemTime::now() - std::time::Duration::from_secs(600);

	let File = std::fs::OpenOptions::new()
		.write(true)
		.open(&Object)
		.expect("open corrupt object");

	File.set_modified(Old).expect("age corrupt object");

	drop(File);

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert!(Report.Corrupt >= 1);

	assert!(Report.Objects_Removed >= 1);

	let JSON = Report.To_JSON();

	assert_eq!(JSON["schema"], "Land.PackageCachePrune/1");

	assert!(JSON["objects_removed"].as_u64().unwrap_or(0) >= 1);

	assert!(!Object.exists(), "aged unreferenced corrupt object swept");

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let (Healed, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	let Healed = Healed.expect("healed stage");

	assert!(Healed.Verification.Verified, "{:?}", Healed.Verification.Errors);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert_eq!(
		Hosted::Digest::Bytes::Fn(
			&std::fs::read(&Object).expect("healed object")
		),
		Digest
	);

	// The checksum object is validated and healed symmetrically.
	let Entries = Package_Cache_Entries(&Land);

	let Stage_Entry = Entries
		.iter()
		.find(|Entry| Entry.Namespace == Cache::Stage_Namespace)
		.expect("stage marker");

	let Marker = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
		Stage_Entry.Payload.clone(),
	)
	.expect("marker payload");

	let Sums_Output = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At.ends_with("SHA256SUMS.txt"))
		.expect("sums output");

	let Sums_Digest = Sums_Output.Digest.clone();

	let Sums_Object = Hosted::Stage::Cache::Object_Path(&Manager, &Sums_Digest)
		.expect("sums object path");

	assert!(Sums_Object.is_file(), "sums object stored inside Land root");

	std::fs::write(&Sums_Object, b"corrupt-sums-object")
		.expect("corrupt sums object");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert!(Report.Corrupt >= 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let (Sums_Healed, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Sums_Healed.expect("sums healed stage").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert_eq!(
		Hosted::Digest::Bytes::Fn(
			&std::fs::read(&Sums_Object).expect("healed sums object")
		),
		Sums_Digest
	);
}

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
