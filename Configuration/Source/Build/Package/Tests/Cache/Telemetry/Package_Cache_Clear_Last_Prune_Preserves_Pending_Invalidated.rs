//! # Build::Package::Tests::Cache::Telemetry::Package_Cache_Clear_Last_Prune_Preserves_Pending_Invalidated: clearing the last-prune snapshot preserves pending invalidated counts

/// Clearing the last-prune snapshot preserves pending invalidated counts.
#[test]
fn Package_Cache_Clear_Last_Prune_Preserves_Pending_Invalidated() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-clear-last-prune");

	let (Source, Plan) =
		Tauri_Stage_Source(&Temp, "package-gc-clear-last-prune");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	let First_Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(First_Report.Kept, 2);

	assert_eq!(Cache::Last_Prune(), Some(First_Report));

	// Cross-owner invalidation leaves pending counts for the next prune; the
	// last-prune snapshot still holds the previous report until cleared.
	assert_eq!(
		Cache::Invalidate_Cross_Owner(
			&Land,
			&[String::from("Element/Sky/Public/product.json")],
		),
		2
	);

	assert!(Cache::Last_Prune().is_some());

	assert_eq!(Cache::Last_Invalidated(), 2);

	Cache::Clear_Last_Prune();

	assert!(Cache::Last_Prune().is_none());

	assert_eq!(Cache::Last_Invalidated(), 2);

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Invalidated, 2);

	assert_eq!(Cache::Last_Invalidated(), 0);

	assert_eq!(Cache::Last_Prune(), Some(Report));

	Cache::Reset_Prune_State();
}

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
