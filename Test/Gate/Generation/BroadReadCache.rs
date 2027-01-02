//! # Test::Gate::Generation::BroadReadCache: complete-input outcome cache for broad-read Gate checks
//!
//! ## Contract
//!
//! - `FullReleaseBypassScopeDisablesOutcomeCaches`: entering
//!   `Validate::Incremental::Bypass_Scope` (the Gate full/release bypass) makes
//!   the complete-digest probes report `Uncached`/`Cache_Disabled` and skips
//!   record writes without deleting the existing pass marker.
//! - `CompleteInputsDigestTracksFilesDirectoriesGlobsAndStampCache`: the shared
//!   `Gate::Complete_Inputs` digest changes when a file, directory or glob
//!   input is created or edited and is stable across unchanged stamp-cached
//!   reads.
//! - `ProfileMatrixCheckCompleteInputsAndOutcomeCache`: the ProfileMatrixCheck
//!   declared inputs cover profile/route/Template/Configuration/Tauri sources,
//!   manifests, Tauri configs/permissions/capabilities, webview sources and the
//!   tauriConfig store section; its outcome cache follows the same
//!   cold/warm/input-change/invalidate/disabled matrix.
//! - `MUST` use TestSupport scratch roots, serialization and environment
//!   guards; no local guard duplicates.
//!
//! ## Limits
//!
//! - Exercises the complete-input digest and outcome cache helpers on scratch
//!   roots; it does not run the full live-tree Gate.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::Path;

use Hosted::Stage::{Cache_Status, Why_Rebuilt};
use LibraryMaintain::Gate::{Checks, Generation::At::Outcome_Cache};

fn Marker_Count(Root: &Path, Check: &str) -> usize {
	TestSupport::Stage::Marker_Count::Fn(
		Root,
		Outcome_Cache::Namespace,
		&Outcome_Cache::Slot(Check, "outcome"),
	)
}

#[test]
fn FullReleaseBypassScopeDisablesOutcomeCaches() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = TestSupport::Scratch::Dir::Fn("land-gate-broad-cache", "bypass");

	let _Environment = TestSupport::Environment::Cache::Fn(&Root, true);

	let _Recheck =
		TestSupport::Environment::Set::Fn("LAND_GATE_OUTCOME_RECHECK", None);

	TestSupport::Scratch::Write::Fn(&Root, ".npmrc", "fixture");

	assert!(Checks::Profile_Matrix_Check_Cache_Record(&Root));

	assert!(Checks::Profile_Matrix_Check_Cache_Probe(&Root).expect("probe").Is_Hit());

	{
		let _Bypass =
			LibraryMaintain::Validate::Incremental::Bypass_Scope::Enter();

		let Probe = Checks::Profile_Matrix_Check_Cache_Probe(&Root).expect("probe");

		assert_eq!(Probe.Cache(), Cache_Status::Uncached);

		assert_eq!(Probe.Why(), Why_Rebuilt::Cache_Disabled);

		assert!(!Checks::Profile_Matrix_Check_Cache_Record(&Root));
	}

	assert!(Checks::Profile_Matrix_Check_Cache_Probe(&Root).expect("probe").Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CompleteInputsDigestTracksFilesDirectoriesGlobsAndStampCache() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = TestSupport::Scratch::Dir::Fn("land-gate-broad-cache", "digest");

	let Entries =
		["Element/Test/File.ts", "Element/Test/Directory", "Element/Test/*.ts"];

	let Missing =
		LibraryMaintain::Gate::Complete_Inputs::Digest(&Root, &Entries);

	TestSupport::Scratch::Write::Fn(&Root, "Element/Test/File.ts", "a");

	let Created =
		LibraryMaintain::Gate::Complete_Inputs::Digest(&Root, &Entries);

	assert_ne!(Missing, Created, "creating a file must change the digest");

	let Stable =
		LibraryMaintain::Gate::Complete_Inputs::Digest(&Root, &Entries);

	assert_eq!(Created, Stable, "unchanged inputs keep the digest");

	TestSupport::Scratch::Write::Fn(&Root, "Element/Test/File.ts", "b");

	let Edited =
		LibraryMaintain::Gate::Complete_Inputs::Digest(&Root, &Entries);

	assert_ne!(Created, Edited, "editing a file must change the digest");

	TestSupport::Scratch::Write::Fn(
		&Root,
		"Element/Test/Directory/Nested.ts",
		"c",
	);

	let Directory =
		LibraryMaintain::Gate::Complete_Inputs::Digest(&Root, &Entries);

	assert_ne!(
		Edited, Directory,
		"adding a directory file must change the digest"
	);

	TestSupport::Scratch::Write::Fn(&Root, "Element/Test/Other.ts", "d");

	let Glob = LibraryMaintain::Gate::Complete_Inputs::Digest(&Root, &Entries);

	assert_ne!(Directory, Glob, "adding a glob match must change the digest");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn ProfileMatrixCheckCompleteInputsAndOutcomeCache() {
	let _Serial = TestSupport::Serial::Fn();

	let Root =
		TestSupport::Scratch::Dir::Fn("land-gate-broad-cache", "profile");

	let _Environment = TestSupport::Environment::Cache::Fn(&Root, true);

	let _Recheck =
		TestSupport::Environment::Set::Fn("LAND_GATE_OUTCOME_RECHECK", None);

	for Path in [
		"Element/Mountain/Cargo.toml",
		"Element/Rest/Cargo.toml",
		".config/land/profiles.toml",
		"Element/Mountain/Configuration/TauriSecurity.json",
		"Element/Mountain/tauri.conf.json",
		"Element/Maintain/Configuration/Source/Build/Resolution/Profile_Descriptor/Invariants.rs",
		"Element/Maintain/Configuration/Source/Build/Resolution/Route/Parse.rs",
	] {
		TestSupport::Scratch::Write::Fn(&Root, Path, "fixture");
	}

	let Declared = Checks::Profile_Matrix_Check_Inputs();

	for Expected in [
		"Element/Mountain/Configuration",
		"Element/Mountain/permissions",
		"Element/Mountain/capabilities",
		"Element/Rest/Configuration/Source",
		"Element/Maintain/Configuration/Source/Tools/TauriSurface",
		"Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",
		"Element/Maintain/Configuration/Source/Validate/Check/Tauri_Config.rs",
		"Dependency/Tauri/Dependency/Tauri/crates/tauri/permissions",
		"Dependency/Tauri/Dependency/PluginsWorkspace/plugins/*/permissions/**",
		"Target/Knowledge.redb#Upstream.TauriConfig",
	] {
		assert!(
			Declared.iter().any(|Each| *Each == Expected),
			"ProfileMatrixCheck inputs must declare {Expected}"
		);
	}

	let First = Checks::Profile_Matrix_Check_Input_Digest(&Root);

	assert!(
		!Checks::Profile_Matrix_Check_Cache_Probe(&Root)
			.expect("probe")
			.Is_Hit()
	);

	assert!(Checks::Profile_Matrix_Check_Cache_Record(&Root));

	assert!(
		Checks::Profile_Matrix_Check_Cache_Probe(&Root)
			.expect("probe")
			.Is_Hit()
	);

	assert_eq!(Marker_Count(&Root, "ProfileMatrixCheck"), 1);

	TestSupport::Scratch::Write::Fn(
		&Root,
		"Element/Mountain/Configuration/TauriSecurity.json",
		"edited",
	);

	let Changed = Checks::Profile_Matrix_Check_Input_Digest(&Root);

	assert_ne!(First, Changed, "Tauri descriptor edit must change the digest");

	let Probe = Checks::Profile_Matrix_Check_Cache_Probe(&Root).expect("probe");

	assert!(!Probe.Is_Hit());

	assert_eq!(Probe.Why(), Why_Rebuilt::Input_Changed);

	assert!(Checks::Profile_Matrix_Check_Cache_Record(&Root));

	assert!(Checks::Profile_Matrix_Check_Cache_Invalidate(&Root));

	assert!(
		!Checks::Profile_Matrix_Check_Cache_Probe(&Root)
			.expect("probe")
			.Is_Hit()
	);

	let Disabled = TestSupport::Scratch::Dir::Fn(
		"land-gate-broad-cache",
		"profile-disabled",
	);

	let _Disabled = TestSupport::Environment::Cache::Fn(&Disabled, false);

	let Disabled_Probe =
		Checks::Profile_Matrix_Check_Cache_Probe(&Disabled).expect("probe");

	assert_eq!(Disabled_Probe.Cache(), Cache_Status::Uncached);

	assert_eq!(Disabled_Probe.Why(), Why_Rebuilt::Cache_Disabled);

	assert!(!Checks::Profile_Matrix_Check_Cache_Record(&Disabled));

	assert_eq!(Marker_Count(&Disabled, "ProfileMatrixCheck"), 0);

	let _ = std::fs::remove_dir_all(&Root);

	let _ = std::fs::remove_dir_all(&Disabled);
}
