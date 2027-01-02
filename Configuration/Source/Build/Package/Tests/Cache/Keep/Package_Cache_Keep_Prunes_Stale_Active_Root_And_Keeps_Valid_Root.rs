//! # Build::Package::Tests::Cache::Keep::Package_Cache_Keep_Prunes_Stale_Active_Root_And_Keeps_Valid_Root: keep prunes a stale active root and keeps a valid root

/// Keep prunes a stale active root and keeps a valid root.
#[test]
fn Package_Cache_Keep_Prunes_Stale_Active_Root_And_Keeps_Valid_Root() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-keep-stale-root");

	let (Source, Plan) =
		Tauri_Stage_Source(&Temp, "package-gc-keep-stale-root");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	let A_Names: Vec<String> = Package_Cache_Entries(&Land)
		.iter()
		.map(|Entry| Entry.Name.clone())
		.collect();

	assert_eq!(A_Names.len(), 2);

	let Package_Root_B = Land.join("built/package-gc-keep-stale-root-b");

	let Source_B = Package_Source {
		Package_Root: Package_Root_B.display().to_string(),

		App_Root: Package_Root_B.join("app").display().to_string(),
		..Source.clone()
	};

	let (Second, ..) = Stage::Stage_Source_With_Decisions(&Source_B, &Plan);

	assert!(Second.expect("second").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 4);

	// Keeping both roots does not protect the first root's markers once its app
	// output is gone; the second root's valid markers survive.
	std::fs::remove_dir_all(PathBuf::from(&Source.Package_Root).join("app"))
		.expect("remove app");

	let Report = Cache::Prune(
		&Land,
		Some(&[
			Source.Package_Root.clone(),
			Package_Root_B.display().to_string(),
		]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Report.Scanned, 4);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Report.Kept, 2);

	assert_eq!(Report.Failed, 0);

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 2);

	assert!(
		Remaining
			.iter()
			.all(|Entry| !A_Names.iter().any(|Name| Name == &Entry.Name))
	);

	Cache::Reset_Prune_State();
}

use std::path::PathBuf;

use crate::Build::Package::{Cache, Schema::{Package_Source}, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
