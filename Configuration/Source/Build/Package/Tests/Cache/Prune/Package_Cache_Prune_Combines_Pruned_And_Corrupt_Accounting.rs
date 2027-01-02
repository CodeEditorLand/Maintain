//! # Build::Package::Tests::Cache::Prune::Package_Cache_Prune_Combines_Pruned_And_Corrupt_Accounting: prune combines pruned and corrupt accounting

/// Prune combines pruned and corrupt accounting.
#[test]
fn Package_Cache_Prune_Combines_Pruned_And_Corrupt_Accounting() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-pruned-corrupt");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-pruned-corrupt");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Copy_Entry = Entries
		.iter()
		.find(|Entry| Entry.Namespace == Cache::Copy_Namespace)
		.expect("copy marker");

	let Copy_Key = Copy_Entry.Key().expect("copy key");

	Manager
		.Write(&Copy_Key, &serde_json::json!({"Schema":"corrupt"}))
		.expect("write corrupt payload");

	// Tampering BUILD.json makes the remaining full-stage marker stale, so one
	// victim is corrupt and one is pruned in the same pass.
	let Manifest = Package_Root.join("BUILD.json");

	let mut Bytes = std::fs::read(&Manifest).expect("read manifest");

	Bytes.extend_from_slice(b"\n");

	std::fs::write(&Manifest, &Bytes).expect("tamper manifest");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Corrupt, 1);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	let Summary = Report.Summary();

	assert!(Summary.contains("scanned=2"));

	assert!(Summary.contains("pruned=1"));

	assert!(Summary.contains("corrupt=1"));

	assert!(Summary.contains("kept=0"));

	assert_eq!(Cache::Last_Prune(), Some(Report));

	// Nonzero Pruned/Corrupt results from a real prune project through
	// Sample::Process::Fn and Build into the package.prune-* budgets.
	let Built = crate::Performance::Metrics::Build::Fn(
		&crate::Performance::Metrics::Sample::Process::Fn(None, None),
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-pruned"
		),
		Some(1)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-corrupt"
		),
		Some(1)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-invalidated"
		),
		Some(0)
	);

	Cache::Reset_Prune_State();
}

use std::path::PathBuf;

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
