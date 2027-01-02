//! # Build::Package::Tests::Cache::Prune::Package_Cache_Prune_With_Dead_Extra_Predicate: prune applies the dead-extra predicate

/// Prune applies the dead-extra predicate.
#[test]
fn Package_Cache_Prune_With_Dead_Extra_Predicate() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-extra-dead");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-extra-dead");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Other_Key = Hosted::Cache::Key::Key::Of(
		"maintain-wind-compile",
		"extra-keep",
		"producer",
		"source",
	)
	.expect("other key");

	Manager
		.Write(&Other_Key, &serde_json::json!({"keep":true}))
		.expect("write other namespace");

	// Owner-supplied dead rows are evicted in the same pass as stale/corrupt
	// rows even when Keep names the active root; the copy marker stays,
	// non-package namespaces are never matched by the Extra predicate, and the
	// next stage records a fresh stage marker.
	let Extra = |Entry: &Hosted::Cache::Entry::Entry| {
		Entry.Namespace == Cache::Stage_Namespace
			|| Entry.Namespace == "maintain-wind-compile"
	};

	let Extra_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Extra;

	let Report = Cache::Prune_With_Dead(
		&Land,
		Some(&[Source.Package_Root.clone()]),
		Cache::Maximum_Entries,
		Some(Extra_Ref),
	);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Report.Failed, 0);

	assert!(Cache::Last_Prune().is_some());

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 1);

	assert_eq!(Remaining[0].Namespace, Cache::Copy_Namespace);

	assert!(
		Manager
			.Entries()
			.iter()
			.any(|Entry| Entry.Namespace == "maintain-wind-compile")
	);

	let (Second, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Second.expect("second").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert!(
		Manager
			.Entries()
			.iter()
			.any(|Entry| Entry.Namespace == "maintain-wind-compile")
	);

	// An Extra predicate that never matches leaves both valid markers intact.
	let Never = |_: &Hosted::Cache::Entry::Entry| false;

	let Never_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Never;

	let Report = Cache::Prune_With_Dead(
		&Land,
		None,
		Cache::Maximum_Entries,
		Some(Never_Ref),
	);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 0);

	assert_eq!(Report.Kept, 2);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// An Extra predicate matching every row still evicts only package markers
	// (both valid markers) and never the unrelated namespace.
	let All = |_: &Hosted::Cache::Entry::Entry| true;

	let All_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &All;

	let Report = Cache::Prune_With_Dead(
		&Land,
		None,
		Cache::Maximum_Entries,
		Some(All_Ref),
	);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert!(
		Manager
			.Entries()
			.iter()
			.any(|Entry| Entry.Namespace == "maintain-wind-compile")
	);

	Cache::Reset_Prune_State();
}

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
