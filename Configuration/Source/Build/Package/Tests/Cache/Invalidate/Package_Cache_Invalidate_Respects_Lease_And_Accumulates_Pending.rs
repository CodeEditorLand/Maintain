//! # Build::Package::Tests::Cache::Invalidate::Package_Cache_Invalidate_Respects_Lease_And_Accumulates_Pending: invalidate respects a held lease and accumulates pending entries

/// Invalidate respects a held lease and accumulates pending entries.
#[test]
fn Package_Cache_Invalidate_Respects_Lease_And_Accumulates_Pending() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-invalidate-lease");

	let (Source, Plan) =
		Tauri_Stage_Source(&Temp, "package-gc-invalidate-lease");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Leased_Key = Entries[0].Key().expect("leased key");

	let Lease = Manager.Lease(&Leased_Key).expect("slot lease");

	// Cross-owner invalidation removes the unleased marker only and records
	// the evicted count for the next prune report; the leased slot survives.
	assert_eq!(
		Cache::Invalidate_Cross_Owner(
			&Land,
			&[String::from("Element/Sky/Public/product.json")],
		),
		1
	);

	assert_eq!(Cache::Last_Invalidated(), 1);

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 1);

	assert_eq!(Remaining[0].Name, Leased_Key.Name);

	drop(Lease);

	assert_eq!(
		Cache::Invalidate_Cross_Owner(
			&Land,
			&[String::from("Element/Sky/Public/product.json")],
		),
		1
	);

	assert_eq!(Cache::Last_Invalidated(), 2);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Invalidated, 2);

	assert_eq!(Cache::Last_Invalidated(), 0);

	Cache::Reset_Prune_State();
}

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
