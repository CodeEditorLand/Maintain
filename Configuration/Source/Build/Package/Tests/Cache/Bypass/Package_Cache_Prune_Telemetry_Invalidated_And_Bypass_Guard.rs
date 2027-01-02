//! # Build::Package::Tests::Cache::Bypass::Package_Cache_Prune_Telemetry_Invalidated_And_Bypass_Guard: prune telemetry reports invalidated entries and respects the bypass guard

/// Prune telemetry reports invalidated entries and respects the bypass guard.
#[test]
fn Package_Cache_Prune_Telemetry_Invalidated_And_Bypass_Guard() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	assert!(Cache::Last_Prune().is_none());

	assert_eq!(Cache::Last_Invalidated(), 0);

	let Temp = Temp::New("package-gc-telemetry");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-telemetry");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// A non-dry Maintain with an unrelated change prunes but never invalidates
	// valid markers, and records a fresh Last_Prune snapshot.
	let Kept = Cache::Maintain(&Land, &[String::from("README.md")], false);

	assert_eq!(Kept.Scanned, 2);

	assert_eq!(Kept.Kept, 2);

	assert_eq!(Kept.Pruned, 0);

	assert_eq!(Kept.Invalidated, 0);

	assert!(Cache::Last_Prune().is_some());

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert_eq!(
		Cache::Invalidate_Cross_Owner(&Land, &[String::from("README.md")]),
		0
	);

	assert_eq!(Cache::Last_Invalidated(), 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert_eq!(
		Cache::Invalidate_Cross_Owner(
			&Land,
			&[String::from("Element/Sky/Public/product.json")],
		),
		2
	);

	assert_eq!(Cache::Last_Invalidated(), 2);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	// A dry-run Maintain neither consumes pending invalidations nor mutates
	// the cache; Clear_Last_Prune clears only the snapshot, not pending counts.
	let Dry = Cache::Maintain(
		&Land,
		&[String::from("Element/Sky/Public/product.json")],
		true,
	);

	assert_eq!(Dry, Cache::Prune_Report::default());

	// Dry-run maintenance never clears or replaces the existing snapshot.
	assert!(Cache::Last_Prune().is_some());

	assert_eq!(Cache::Last_Invalidated(), 2);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	Cache::Clear_Last_Prune();

	assert!(Cache::Last_Prune().is_none());

	assert_eq!(Cache::Last_Invalidated(), 2);

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 0);

	assert_eq!(Report.Invalidated, 2);

	assert_eq!(Cache::Last_Invalidated(), 0);

	assert_eq!(Cache::Last_Prune(), Some(Report.clone()));

	let JSON = Report.To_JSON();

	assert_eq!(JSON["invalidated"], 2);

	assert!(Report.Summary().contains("invalidated=2"));

	assert!(Report.Summary().contains("objects-removed=0"));

	assert!(Report.Summary().contains("reclaimed-bytes=0"));

	Cache::Reset_Prune_State();

	assert!(Cache::Last_Prune().is_none());

	assert_eq!(Cache::Last_Invalidated(), 0);

	assert!(
		crate::Performance::Metrics::Sample::Process::Fn(None, None)
			.Package_Prune
			.is_none()
	);

	// Automatic prune guard: bypass scope disables it; otherwise it matches
	// the shared cache gate.
	{
		let _Bypass = crate::Validate::Incremental::Bypass_Scope::Enter();

		assert!(!Stage::Automatic_Prune_Active());
	}

	assert_eq!(Stage::Automatic_Prune_Active(), Hosted::Cache::Enabled::Fn());
}

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
