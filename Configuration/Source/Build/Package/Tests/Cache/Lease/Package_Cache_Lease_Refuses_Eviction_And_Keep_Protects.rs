//! # Build::Package::Tests::Cache::Lease::Package_Cache_Lease_Refuses_Eviction_And_Keep_Protects: a held lease refuses eviction while keep protects the active package root

/// A held lease refuses eviction while keep protects the active package root.
#[test]
fn Package_Cache_Lease_Refuses_Eviction_And_Keep_Protects() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-lease");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-lease");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// Keep the active package root: both valid markers survive.
	let Report = Cache::Prune(
		&Land,
		Some(&[Source.Package_Root.clone()]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Kept, 2);

	assert_eq!(Report.Pruned, 0);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// A held lease refuses eviction; the other marker is removed and the
	// refused eviction is reported as Failed, never silently dropped.
	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Leased_Key = Entries[0].Key().expect("leased key");

	let Lease = Manager.Lease(&Leased_Key).expect("slot lease");

	let Report = Cache::Prune(
		&Land,
		Some(&[String::from("C:/elsewhere/other-package")]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Report.Failed, 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	assert_eq!(Cache::Last_Prune(), Some(Report));

	// The lease-refused Failed count and Pruned count are projected through
	// Sample::Process::Fn and the package.prune-* budgets.
	let Built = crate::Performance::Metrics::Build::Fn(
		&crate::Performance::Metrics::Sample::Process::Fn(None, None),
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-failed"
		),
		Some(1)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-pruned"
		),
		Some(2)
	);

	drop(Lease);

	let Report = Cache::Prune(
		&Land,
		Some(&[String::from("C:/elsewhere/other-package")]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	// Keep never protects a marker whose package outputs are gone.
	let (Again, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Again.expect("again").Verification.Verified);

	std::fs::remove_dir_all(PathBuf::from(&Source.Package_Root).join("app"))
		.expect("remove app");

	let Report = Cache::Prune(
		&Land,
		Some(&[Source.Package_Root.clone()]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	Cache::Reset_Prune_State();
}

use std::path::PathBuf;

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
