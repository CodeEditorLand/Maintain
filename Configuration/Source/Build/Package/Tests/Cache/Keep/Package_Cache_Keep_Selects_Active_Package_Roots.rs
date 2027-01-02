//! # Build::Package::Tests::Cache::Keep::Package_Cache_Keep_Selects_Active_Package_Roots: keep selects the active package roots

/// Keep selects the active package roots.
#[test]
fn Package_Cache_Keep_Selects_Active_Package_Roots() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-keep-roots");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-keep-roots");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	let A_Names: Vec<String> = Package_Cache_Entries(&Land)
		.iter()
		.map(|Entry| Entry.Name.clone())
		.collect();

	assert_eq!(A_Names.len(), 2);

	let Package_Root_B = Land.join("built/package-gc-keep-roots-b");

	let Source_B = Package_Source {
		Package_Root: Package_Root_B.display().to_string(),

		App_Root: Package_Root_B.join("app").display().to_string(),
		..Source.clone()
	};

	let (Second, ..) = Stage::Stage_Source_With_Decisions(&Source_B, &Plan);

	assert!(Second.expect("second").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 4);

	// Keep naming both active roots protects all four markers.
	let Both = Cache::Prune(
		&Land,
		Some(&[
			Source.Package_Root.clone(),
			Package_Root_B.display().to_string(),
		]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Both.Scanned, 4);

	assert_eq!(Both.Pruned, 0);

	assert_eq!(Both.Kept, 4);

	assert_eq!(Both.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 4);

	// Keep selects only the first package root: the second root's valid markers
	// are evicted while the first root's markers survive and entry bytes are
	// reclaimed.
	let Report = Cache::Prune(
		&Land,
		Some(&[Source.Package_Root.clone()]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Report.Scanned, 4);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Report.Kept, 2);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Reclaimed_Bytes > 0);

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 2);

	assert!(
		Remaining
			.iter()
			.all(|Entry| A_Names.iter().any(|Name| Name == &Entry.Name))
	);

	// The bounded cap applies after Keep filtering: keeping only the first root
	// with cap=1 prunes one of its two survivors deterministically (copy
	// namespace sorts before stage namespace at equal Updated).
	let Report = Cache::Prune(&Land, Some(&[Source.Package_Root.clone()]), 1);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Report.Failed, 0);

	let Capped = Package_Cache_Entries(&Land);

	assert_eq!(Capped.len(), 1);

	assert_eq!(Capped[0].Namespace, Cache::Stage_Namespace);

	Cache::Reset_Prune_State();
}

use crate::Build::Package::{Cache, Schema::{Package_Source}, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
