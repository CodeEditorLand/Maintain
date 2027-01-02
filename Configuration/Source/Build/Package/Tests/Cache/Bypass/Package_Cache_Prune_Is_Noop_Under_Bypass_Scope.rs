//! # Build::Package::Tests::Cache::Bypass::Package_Cache_Prune_Is_Noop_Under_Bypass_Scope: package cache prune is a no-op under a bypass scope

/// Package cache prune is a no-op under a bypass scope.
#[test]
fn Package_Cache_Prune_Is_Noop_Under_Bypass_Scope() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-bypass-prune");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-bypass-prune");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let First_Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(First_Report.Kept, 2);

	assert!(Cache::Last_Prune().is_some());

	// Leave one pending invalidation and one corrupt payload marker so a real
	// prune would evict and report it; bypass must do neither.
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

	drop(Lease);

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 1);

	let Remaining_Key = Remaining[0].Key().expect("remaining key");

	Manager
		.Write(&Remaining_Key, &serde_json::json!({"Schema":"corrupt"}))
		.expect("write corrupt payload");

	assert_eq!(Cache::Last_Invalidated(), 1);

	assert!(Cache::Last_Prune().is_some());

	{
		let _Outer = crate::Validate::Incremental::Bypass_Scope::Enter();

		{
			let _Inner = crate::Validate::Incremental::Bypass_Scope::Enter();

			assert_eq!(
				Cache::Prune(&Land, None, Cache::Maximum_Entries),
				Cache::Prune_Report::default()
			);
		}

		// Leaving the inner scope keeps bypass active at depth 1.
		assert_eq!(
			Cache::Prune(&Land, None, Cache::Maximum_Entries),
			Cache::Prune_Report::default()
		);

		let Dead = |_: &Hosted::Cache::Entry::Entry| true;

		let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

		assert_eq!(
			Cache::Prune_With_Dead(
				&Land,
				None,
				Cache::Maximum_Entries,
				Some(Dead_Ref),
			),
			Cache::Prune_Report::default()
		);

		assert_eq!(Package_Cache_Entries(&Land).len(), 1);

		assert_eq!(Cache::Last_Invalidated(), 1);

		assert!(Cache::Last_Prune().is_none());
	}

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 1);

	assert_eq!(Report.Corrupt, 1);

	assert_eq!(Report.Pruned, 0);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Report.Invalidated, 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert_eq!(Cache::Last_Invalidated(), 0);

	Cache::Reset_Prune_State();
}

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
