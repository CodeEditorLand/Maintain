//! # Build::Package::Tests::Cache::Invalidate::Package_Cache_Pipeline_And_Watch_Hooks_Invalidate_Cross_Owner_Only: pipeline and watch hooks invalidate only package entries

/// Pipeline and watch hooks invalidate only package entries.
#[test]
fn Package_Cache_Pipeline_And_Watch_Hooks_Invalidate_Cross_Owner_Only() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("package-gc-hooks");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-hooks");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Other_Key = Hosted::Cache::Key::Key::Of(
		"maintain-wind-compile",
		"hook-keep",
		"producer",
		"source",
	)
	.expect("other key");

	Manager
		.Write(&Other_Key, &serde_json::json!({"keep":true}))
		.expect("write other namespace");

	let Other_Present = || {
		Manager
			.Entries()
			.iter()
			.any(|Entry| Entry.Namespace == "maintain-wind-compile")
	};

	// Pipeline negative control: unrelated paths leave package entries intact.
	assert_eq!(
		crate::Build::Pipeline::Maintenance::Invalidate_Verification::Fn(
			&Land,
			&[String::from("README.md")],
		),
		0
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert!(Other_Present());

	// Pipeline cross-owner product change invalidates only package entries; the
	// return value stays the verification-entry count (zero here).
	assert_eq!(
		crate::Build::Pipeline::Maintenance::Invalidate_Verification::Fn(
			&Land,
			&[String::from("Element/Sky/Public/product.json")],
		),
		0
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert!(Other_Present());

	let (Again, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Again.expect("again").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// Watch negative control: unrelated paths leave package entries intact.
	assert_eq!(
		crate::Build::Watch::Invalidate_Changed::Fn(
			&Land,
			&[String::from("README.md")]
		),
		0
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert!(Other_Present());

	// Watch cross-owner package source change invalidates only package entries;
	// the return value stays the verification-entry count (zero here).
	assert_eq!(
		crate::Build::Watch::Invalidate_Changed::Fn(
			&Land,
			&[String::from(
				"Element/Maintain/Configuration/Source/Build/Package/Stage.rs",
			)],
		),
		0
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert!(Other_Present());

	let Real = Root();

	let Watch_Plan = crate::Build::Watch::Map::Fn(
		&Real,
		&crate::Build::Watch::Batch::Struct::From_Paths(
			&Real,
			&[String::from("Element/Maintain/Configuration/Source/Gate.rs")],
		),
	)
	.expect("watch plan");

	let mut Changed_Plan = Watch_Plan.clone();

	Changed_Plan.Changed =
		vec![String::from("Element/Sky/Public/product.json")];

	assert!(!Changed_Plan.Bypasses_Cache());

	let (Before_Plan, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Before_Plan.expect("before plan").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// Dry runs and cache-bypassing plans skip package invalidation.
	assert_eq!(
		crate::Build::Watch::Invalidate_Plan::Fn(&Land, &Changed_Plan, true),
		0
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let mut Bypass_Plan = Changed_Plan.clone();

	Bypass_Plan.Full_Fallback = true;

	assert!(Bypass_Plan.Bypasses_Cache());

	assert_eq!(
		crate::Build::Watch::Invalidate_Plan::Fn(&Land, &Bypass_Plan, false),
		0
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// The post-run verification prune leaves package cache entries intact.
	let _ = crate::Build::Watch::Prune_Plan::Fn(&Land, &Changed_Plan, false);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// A cached non-dry plan invalidates package entries through the hook.
	let _ = crate::Build::Watch::Invalidate_Plan::Fn(&Land, &Changed_Plan, false);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert!(Other_Present());
}

use crate::Build::Package::Stage;
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Root::Fn as Root;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
