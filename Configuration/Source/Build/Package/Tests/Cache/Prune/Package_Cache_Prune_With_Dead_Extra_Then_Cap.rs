//! # Build::Package::Tests::Cache::Prune::Package_Cache_Prune_With_Dead_Extra_Then_Cap: prune applies the dead-extra predicate before the bounded cap

/// Prune applies the dead-extra predicate before the bounded cap.
#[test]
fn Package_Cache_Prune_With_Dead_Extra_Then_Cap() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-extra-cap");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-extra-cap");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Package_Root_B = Land.join("built/package-gc-extra-cap-b");

	let Source_B = Package_Source {
		Package_Root: Package_Root_B.display().to_string(),

		App_Root: Package_Root_B.join("app").display().to_string(),
		..Source.clone()
	};

	let (Second, ..) = Stage::Stage_Source_With_Decisions(&Source_B, &Plan);

	assert!(Second.expect("second").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 4);

	// Extra evicts both copy markers first; the cap then applies to the two
	// remaining stage markers and keeps only one.
	let Extra = |Entry: &Hosted::Cache::Entry::Entry| {
		Entry.Namespace == Cache::Copy_Namespace
	};

	let Extra_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Extra;

	let Report = Cache::Prune_With_Dead(&Land, None, 1, Some(Extra_Ref));

	assert_eq!(Report.Scanned, 4);

	assert_eq!(Report.Pruned, 3);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Report.Failed, 0);

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 1);

	assert_eq!(Remaining[0].Namespace, Cache::Stage_Namespace);

	Cache::Reset_Prune_State();
}

use crate::Build::Package::{Cache, Schema::{Package_Source}, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
