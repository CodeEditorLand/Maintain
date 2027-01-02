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
//! - `TemplateCheckCompleteInputsAndOutcomeCache`: the TemplateCheck declared
//!   inputs cover template sources, READMEs, `.npmrc`, generated projections,
//!   profiles/config and icon art; its complete-digest outcome cache misses
//!   cold, hits warm, misses with `Input_Changed` after an input edit, evicts
//!   on invalidation, honors forced recheck and records nothing when disabled.
//! - `ProfileMatrixCheckCompleteInputsAndOutcomeCache`: the ProfileMatrixCheck
//!   declared inputs cover profile/route/Template/Configuration/Tauri sources,
//!   manifests, Tauri configs/permissions/capabilities, webview sources and the
//!   tauriConfig store section; its outcome cache follows the same
//!   cold/warm/input-change/invalidate/disabled matrix.
//! - `VerificationMatrixCompleteInputsAndOutcomeCache`: the
//!   VerificationMatrixCheck inputs include compiled Gate/VerificationMatrix
//!   sources plus every matrix test/evidence path; editing one referenced test
//!   file changes the digest and misses the cached pass.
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

	assert!(Checks::Template_Check_Cache_Record(&Root));

	assert!(Checks::Template_Check_Cache_Probe(&Root).expect("probe").Is_Hit());

	{
		let _Bypass =
			LibraryMaintain::Validate::Incremental::Bypass_Scope::Enter();

		let Probe = Checks::Template_Check_Cache_Probe(&Root).expect("probe");

		assert_eq!(Probe.Cache(), Cache_Status::Uncached);

		assert_eq!(Probe.Why(), Why_Rebuilt::Cache_Disabled);

		assert!(!Checks::Template_Check_Cache_Record(&Root));
	}

	assert!(Checks::Template_Check_Cache_Probe(&Root).expect("probe").Is_Hit());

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
fn TemplateCheckCompleteInputsAndOutcomeCache() {
	let _Serial = TestSupport::Serial::Fn();

	let Root =
		TestSupport::Scratch::Dir::Fn("land-gate-broad-cache", "template");

	let _Environment = TestSupport::Environment::Cache::Fn(&Root, true);

	let _Recheck =
		TestSupport::Environment::Set::Fn("LAND_GATE_OUTCOME_RECHECK", None);

	for Path in [
		"Element/Test/Source/Template.rs",
		"Element/Test/README.md",
		"Element/README.md",
		".config/land/profiles.toml",
		".npmrc",
		"Element/Mountain/app-icon.svg",
	] {
		TestSupport::Scratch::Write::Fn(&Root, Path, "fixture");
	}

	let Declared = Checks::Template_Check_Inputs();

	for Expected in [
		"Element/*/Source/Template.rs",
		"Element/*/README.md",
		"Element/README.md",
		".npmrc",
		".config/land/profiles.toml",
		".config/land/generated",
		"Element/Mountain/*.svg",
	] {
		assert!(
			Declared.iter().any(|Each| *Each == Expected),
			"TemplateCheck inputs must declare {Expected}"
		);
	}

	let First = Checks::Template_Check_Input_Digest(&Root);

	assert!(
		!Checks::Template_Check_Cache_Probe(&Root).expect("probe").Is_Hit()
	);

	assert!(Checks::Template_Check_Cache_Record(&Root));

	assert!(Checks::Template_Check_Cache_Probe(&Root).expect("probe").Is_Hit());

	assert_eq!(Marker_Count(&Root, "TemplateCheck"), 1);

	TestSupport::Scratch::Write::Fn(
		&Root,
		".config/land/profiles.toml",
		"edited",
	);

	let Changed = Checks::Template_Check_Input_Digest(&Root);

	assert_ne!(First, Changed, "profile source edit must change the digest");

	let Probe = Checks::Template_Check_Cache_Probe(&Root).expect("probe");

	assert!(!Probe.Is_Hit());

	assert_eq!(Probe.Why(), Why_Rebuilt::Input_Changed);

	assert!(Checks::Template_Check_Cache_Record(&Root));

	assert!(Checks::Template_Check_Cache_Invalidate(&Root));

	assert!(
		!Checks::Template_Check_Cache_Probe(&Root).expect("probe").Is_Hit()
	);

	let _Forced = TestSupport::Environment::Set::Fn(
		"LAND_GATE_OUTCOME_RECHECK",
		Some("1"),
	);

	let Forced = Checks::Template_Check_Cache_Probe(&Root).expect("probe");

	assert_eq!(Forced.Cache(), Cache_Status::Uncached);

	assert_eq!(Forced.Why(), Why_Rebuilt::Always_Run);

	drop(_Forced);

	let Disabled = TestSupport::Scratch::Dir::Fn(
		"land-gate-broad-cache",
		"template-disabled",
	);

	let _Disabled = TestSupport::Environment::Cache::Fn(&Disabled, false);

	let _Disabled_Recheck =
		TestSupport::Environment::Set::Fn("LAND_GATE_OUTCOME_RECHECK", None);

	TestSupport::Scratch::Write::Fn(&Disabled, ".npmrc", "fixture");

	let Disabled_Probe =
		Checks::Template_Check_Cache_Probe(&Disabled).expect("probe");

	assert_eq!(Disabled_Probe.Cache(), Cache_Status::Uncached);

	assert_eq!(Disabled_Probe.Why(), Why_Rebuilt::Cache_Disabled);

	assert!(!Checks::Template_Check_Cache_Record(&Disabled));

	assert_eq!(Marker_Count(&Disabled, "TemplateCheck"), 0);

	let _ = std::fs::remove_dir_all(&Root);

	let _ = std::fs::remove_dir_all(&Disabled);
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

#[test]
fn VerificationMatrixCompleteInputsAndOutcomeCache() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = TestSupport::Scratch::Dir::Fn("land-gate-broad-cache", "matrix");

	let _Environment = TestSupport::Environment::Cache::Fn(&Root, true);

	let _Recheck =
		TestSupport::Environment::Set::Fn("LAND_GATE_OUTCOME_RECHECK", None);

	let Inputs = Checks::Verification_Matrix_Inputs();

	for Expected in [
		"Element/Maintain/Configuration/Source/Gate.rs",
		"Element/Maintain/Configuration/Source/Gate/Checks.rs",
		"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
		"Element/Maintain/Configuration/Source/VerificationMatrix",
		"Element/Maintain/VerificationMatrix/Source",
		"Element/Maintain/Configuration/Source/Registry.rs",
		"Element/Maintain/Scenario/Source",
	] {
		assert!(
			Inputs.iter().any(|Each| *Each == Expected),
			"VerificationMatrixCheck inputs must declare {Expected}"
		);
	}

	assert!(
		Inputs.iter().any(|Each| {
			Each.starts_with("Element/")
				&& Each.ends_with(".rs")
				&& !Each.starts_with("Element/Maintain/Configuration/Source/")
		}),
		"VerificationMatrixCheck inputs must include matrix test files"
	);

	let Sample = Inputs
		.iter()
		.copied()
		.find(|Each| {
			Each.starts_with("Element/")
				&& Each.ends_with(".rs")
				&& !Each.starts_with("Element/Maintain/Configuration/Source/")
		})
		.expect("a matrix test path");

	let First = Checks::Verification_Matrix_Input_Digest(&Root);

	assert!(
		!Checks::Verification_Matrix_Cache_Probe(&Root)
			.expect("probe")
			.Is_Hit()
	);

	assert!(Checks::Verification_Matrix_Cache_Record(&Root));

	assert!(
		Checks::Verification_Matrix_Cache_Probe(&Root).expect("probe").Is_Hit()
	);

	assert_eq!(Marker_Count(&Root, "VerificationMatrixCheck"), 1);

	TestSupport::Scratch::Write::Fn(&Root, Sample, "// test anchor\n");

	let Changed = Checks::Verification_Matrix_Input_Digest(&Root);

	assert_ne!(
		First, Changed,
		"editing a matrix test file must change the digest"
	);

	let Probe = Checks::Verification_Matrix_Cache_Probe(&Root).expect("probe");

	assert!(!Probe.Is_Hit());

	assert_eq!(Probe.Why(), Why_Rebuilt::Input_Changed);

	assert!(Checks::Verification_Matrix_Cache_Record(&Root));

	assert!(Checks::Verification_Matrix_Cache_Invalidate(&Root));

	assert!(
		!Checks::Verification_Matrix_Cache_Probe(&Root)
			.expect("probe")
			.Is_Hit()
	);

	let _ = std::fs::remove_dir_all(&Root);
}
