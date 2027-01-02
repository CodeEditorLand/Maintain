//! # Build::Package::Tests::Cache::Invalidate::Package_Cache_Cross_Owner_Invalidation_And_Maintain: cross-owner invalidation folds package entries through Maintain

/// Cross-owner invalidation folds package entries through Maintain.
#[test]
fn Package_Cache_Cross_Owner_Invalidation_And_Maintain() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-invalidate");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-invalidate");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert!(!Cache::Cross_Owner_Changed(&[String::from("README.md")]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"./Element/Sky/Public/product.json"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"  Element/Sky/Public/product.json  "
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element\\Maintain\\Configuration\\Source\\Build\\Resolution\\Plan.rs"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Build/Package/Stage.rs"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		".config/land/config.json"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"built/win-x64/Bundled/Bundled/debug-bundled/BUILD.json"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Configuration/Profile.rs"
	)]));

	let Empty: &[String] = &[];

	assert!(!Cache::Cross_Owner_Changed(Empty));

	assert!(!Cache::Cross_Owner_Changed(&[String::new()]));

	assert!(!Cache::Cross_Owner_Changed(&[String::from("   ")]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Mountain/Cargo.toml"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/SideCar/Cache.json"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Build/Contract/Target.rs"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Configuration.rs"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Build/Resolution.rs"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		r".config\land\config.json"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from("built/")]));

	assert!(!Cache::Cross_Owner_Changed(&[String::from(
		"Element/Sky/Public/other.json"
	)]));

	assert!(!Cache::Cross_Owner_Changed(&[String::from(
		"Element/Sky/Public/product.json.bak"
	)]));

	assert!(!Cache::Cross_Owner_Changed(&[String::from(
		"built-other/package/BUILD.json"
	)]));

	assert!(!Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Build/PackageExtra/Stage.rs"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Build/Package"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Build/Resolution"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(".config/land")]));

	assert!(Cache::Cross_Owner_Changed(&[String::from("built")]));

	assert!(Cache::Cross_Owner_Changed(&[
		String::from("README.md"),
		String::from("Element/Sky/Public/product.json"),
	]));

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Other_Key = Hosted::Cache::Key::Key::Of(
		"maintain-wind-compile",
		"keep-me",
		"producer",
		"source",
	)
	.expect("other key");

	Manager
		.Write(&Other_Key, &serde_json::json!({"keep":true}))
		.expect("write other namespace");

	assert_eq!(
		Cache::Invalidate_Cross_Owner(&Land, &[String::from("README.md")]),
		0
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert_eq!(
		Cache::Invalidate_Cross_Owner(
			&Land,
			&[
				String::from("README.md"),
				String::from("Element/Sky/Public/product.json"),
			],
		),
		2
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert!(
		Manager
			.Entries()
			.iter()
			.any(|Entry| Entry.Namespace == "maintain-wind-compile")
	);

	let (Again, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Again.expect("again").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Dry = Cache::Maintain(
		&Land,
		&[String::from("Element/Sky/Public/product.json")],
		true,
	);

	assert_eq!(Dry, Cache::Prune_Report::default());

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Done = Cache::Maintain(
		&Land,
		&[String::from("Element/Sky/Public/product.json")],
		false,
	);

	assert_eq!(Done.Scanned, 0);

	// The real Maintain pass folds both cross-owner invalidations (2 + 2)
	// into its prune report before the bounded prune.
	assert_eq!(Done.Invalidated, 4);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert!(
		Manager
			.Entries()
			.iter()
			.any(|Entry| Entry.Namespace == "maintain-wind-compile")
	);

	// Invalidation on an empty package namespace is a no-op and preserves the
	// unrelated namespace.
	assert_eq!(Cache::Invalidate(&Land), 0);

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
