//! # Build::Package::Tests::Cache::Lease::Package_Cache_Prune_With_Dead_Extra_Respects_Lease: prune with a dead-extra predicate respects a held lease

/// Prune with a dead-extra predicate respects a held lease.
#[test]
fn Package_Cache_Prune_With_Dead_Extra_Respects_Lease() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-extra-lease");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-extra-lease");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Leased_Key = Entries[0].Key().expect("leased key");

	let Lease = Manager.Lease(&Leased_Key).expect("slot lease");

	let All = |_: &Hosted::Cache::Entry::Entry| true;

	let All_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &All;

	// Extra selects both markers, but the held lease refuses one eviction; the
	// refused row is reported as Failed and survives until the lease is
	// dropped.
	let Report = Cache::Prune_With_Dead(
		&Land,
		None,
		Cache::Maximum_Entries,
		Some(All_Ref),
	);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Failed, 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	drop(Lease);

	let Report = Cache::Prune_With_Dead(
		&Land,
		None,
		Cache::Maximum_Entries,
		Some(All_Ref),
	);

	assert_eq!(Report.Scanned, 1);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	Cache::Reset_Prune_State();
}

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
