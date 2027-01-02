//! # Build::Package::Tests::Cache::Maintain::Package_Cache_Maintain_Unrelated_Prunes_Stale_Without_Invalidating: Maintain with unrelated changes prunes stale entries without invalidating

/// Maintain with unrelated changes prunes stale entries without invalidating.
#[test]
fn Package_Cache_Maintain_Unrelated_Prunes_Stale_Without_Invalidating() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-maintain-stale");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-maintain-stale");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manifest = Package_Root.join("BUILD.json");

	let mut Bytes = std::fs::read(&Manifest).expect("read manifest");

	Bytes.extend_from_slice(b"\n");

	std::fs::write(&Manifest, &Bytes).expect("tamper manifest");

	// Unrelated Maintain prunes the stale stage marker without invalidating the
	// valid copy marker; the next stage heals the manifest and re-records.
	let Report = Cache::Maintain(&Land, &[String::from("README.md")], false);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Report.Invalidated, 0);

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 1);

	assert_eq!(Remaining[0].Namespace, Cache::Copy_Namespace);

	assert_eq!(Cache::Last_Invalidated(), 0);

	let (Healed, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Healed.expect("healed").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	Cache::Reset_Prune_State();
}

use std::path::PathBuf;

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
