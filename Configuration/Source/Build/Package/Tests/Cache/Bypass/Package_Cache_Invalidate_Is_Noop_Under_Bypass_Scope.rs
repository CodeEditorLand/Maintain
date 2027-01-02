//! # Build::Package::Tests::Cache::Bypass::Package_Cache_Invalidate_Is_Noop_Under_Bypass_Scope: package cache invalidation is a no-op under a bypass scope

/// Package cache invalidation is a no-op under a bypass scope.
#[test]
fn Package_Cache_Invalidate_Is_Noop_Under_Bypass_Scope() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-bypass-invalidate");

	let (Source, Plan) =
		Tauri_Stage_Source(&Temp, "package-gc-bypass-invalidate");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let First_Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(First_Report.Kept, 2);

	assert!(Cache::Last_Prune().is_some());

	// Produce one pending invalidation while keeping one leased marker, so the
	// bypass no-op can prove pending counts and entries survive while only the
	// last-prune snapshot is cleared.
	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Leased_Key = Entries[0].Key().expect("leased key");

	let Lease = Manager.Lease(&Leased_Key).expect("slot lease");

	assert_eq!(
		Cache::Invalidate_Cross_Owner(
			&Land,
			&[String::from("Element/Sky/Public/product.json")],
		),
		1
	);

	assert_eq!(Cache::Last_Invalidated(), 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	assert!(Cache::Last_Prune().is_some());

	drop(Lease);

	{
		let _Outer = crate::Validate::Incremental::Bypass_Scope::Enter();

		// DryRun inside bypass preserves the existing Last_Prune snapshot; the
		// bypass no-op clears it only on non-dry maintenance paths.
		assert_eq!(
			Cache::Maintain(
				&Land,
				&[String::from("Element/Sky/Public/product.json")],
				true,
			),
			Cache::Prune_Report::default()
		);

		assert!(Cache::Last_Prune().is_some());

		assert_eq!(Package_Cache_Entries(&Land).len(), 1);

		assert_eq!(Cache::Last_Invalidated(), 1);

		{
			let _Inner = crate::Validate::Incremental::Bypass_Scope::Enter();

			assert_eq!(Cache::Invalidate(&Land), 0);
		}

		// Leaving the inner scope keeps bypass active at depth 1.
		assert_eq!(Cache::Invalidate(&Land), 0);

		assert_eq!(
			Cache::Invalidate_Cross_Owner(
				&Land,
				&[String::from("Element/Sky/Public/product.json")],
			),
			0
		);

		assert_eq!(
			Cache::Maintain(
				&Land,
				&[String::from("Element/Sky/Public/product.json")],
				false,
			),
			Cache::Prune_Report::default()
		);

		assert_eq!(Package_Cache_Entries(&Land).len(), 1);

		assert_eq!(Cache::Last_Invalidated(), 1);

		assert_eq!(
			Cache::Invalidate_Cross_Owner(&Land, &[String::from("README.md")]),
			0
		);

		assert!(Cache::Last_Prune().is_none());
	}

	// Outside bypass the remaining marker is evicted and pending counts fold
	// into the next prune report (1 + 1 = 2).
	assert_eq!(Cache::Invalidate(&Land), 1);

	assert_eq!(Cache::Last_Invalidated(), 2);

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Invalidated, 2);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	Cache::Reset_Prune_State();
}

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
