//! # Build::Package::Tests::Stage::Reuses_Unchanged_Manifest_Checksums_And_Verify_Report_Across_Stages: stage reuses unchanged manifest checksums and verify report across stages

/// Stage reuses unchanged manifest checksums and verify report across stages.
#[test]
fn Reuses_Unchanged_Manifest_Checksums_And_Verify_Report_Across_Stages() {
	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("reuse");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "reuse");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let (First, First_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let First = First.expect("first stage");

	assert!(First.Verification.Verified, "{:?}", First.Verification.Errors);

	assert_eq!(First_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	let Report = serde_json::to_string_pretty(&First.Verification)
		.expect("render verify report");

	let Probe =
		crate::Build::Package::Probe::Probe_Package(&Package_Root, &Report);

	assert!(Probe.Passed, "{:?}", Probe.Findings);

	let Manifest_Path = Package_Root.join("BUILD.json");

	let Sums_Path = Package_Root.join("SHA256SUMS.txt");

	let Manifest_Bytes =
		std::fs::read(&Manifest_Path).expect("read BUILD.json");

	let Sums_Bytes = std::fs::read(&Sums_Path).expect("read SHA256SUMS.txt");

	let Manifest_Modified = std::fs::metadata(&Manifest_Path)
		.expect("manifest metadata")
		.modified()
		.expect("manifest modified");

	let Sums_Modified = std::fs::metadata(&Sums_Path)
		.expect("sums metadata")
		.modified()
		.expect("sums modified");

	// The second stage is a cache hit and must reuse BUILD.json (including
	// Created_At), SHA256SUMS.txt and the verify report captured before it.
	let (Second, Second_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Second = Second.expect("second stage");

	assert_eq!(Second_Decision.Cache, Hosted::Stage::Cache_Status::Hit);

	assert_eq!(Second_Decision.Why, Hosted::Stage::Why_Rebuilt::Current);

	assert_eq!(Second_Decision.Reused, 4);

	assert_eq!(Second_Decision.Copied, 0);

	assert_eq!(Second_Decision.Removed, 0);

	assert!(Second.Verification.Verified, "{:?}", Second.Verification.Errors);

	assert_eq!(Second.Manifest.Created_At, First.Manifest.Created_At);

	assert_eq!(Second.Manifest_SHA256, First.Manifest_SHA256);

	assert_eq!(Second.Sums_SHA256, First.Sums_SHA256);

	assert_eq!(Second.Sums_Entries, First.Sums_Entries);

	assert_eq!(
		std::fs::read(&Manifest_Path).expect("read reused BUILD.json"),
		Manifest_Bytes
	);

	assert_eq!(
		std::fs::read(&Sums_Path).expect("read reused SHA256SUMS.txt"),
		Sums_Bytes
	);

	assert_eq!(
		std::fs::metadata(&Manifest_Path)
			.expect("reused manifest metadata")
			.modified()
			.expect("reused manifest modified"),
		Manifest_Modified
	);

	assert_eq!(
		std::fs::metadata(&Sums_Path)
			.expect("reused sums metadata")
			.modified()
			.expect("reused sums modified"),
		Sums_Modified
	);

	// Shared-package lane reuse: the conformance lane probes the package with
	// the verify report captured before the trace lane staged it again.
	let Reused_Probe =
		crate::Build::Package::Probe::Probe_Package(&Package_Root, &Report);

	assert!(Reused_Probe.Passed, "{:?}", Reused_Probe.Findings);

	assert!(Reused_Probe.Manifest_Digest_Matched);

	assert!(Reused_Probe.Fresh_Verified);
}

use std::path::PathBuf;

use crate::Build::Package::Stage;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
