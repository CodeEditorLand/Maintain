//! # Test::Gate::Gate::Variant_Coverage: VariantCoverageCheck inputs, outcome cache and changed-file selection
//!
//! ## Contract
//!
//! - `VariantCoverageCheckCompleteInputsAndOutcomeCache`: the
//!   VariantCoverageCheck declared inputs cover the variant-coverage check,
//!   FeatureCore/ProfileSurfaces, Build/Resolution/Profile_Descriptor/Route,
//!   Template/Configuration sources, DeriveTransport, the shared Common Surface
//!   framework, profiles/config and the derived/upstream knowledge selectors;
//!   its complete-digest outcome cache misses cold, hits warm, misses with
//!   `Input_Changed` after an input edit, evicts on invalidation and records
//!   nothing when caching is disabled.
//! - `VariantCoverageCheckSelectedForChangedFiles`: a changed file under the
//!   VariantCoverageCheck declared inputs (the check source itself or
//!   FeatureCore/ProfileSurfaces) selects the named `VariantCoverageCheck` gate
//!   with explicit reasons instead of falling back to the full matrix.
//! - `MUST` use TestSupport scratch roots, serialization and environment
//!   guards; no local guard duplicates.
//!
//! ## Limits
//!
//! - Exercises the complete-input digest, outcome cache and selection plan on
//!   scratch roots and the real matrix metadata; it does not run the live-tree
//!   Gate. Capability/owner invariant negative controls live with the check in
//!   `Element/Maintain/Configuration/Source/Gate/Check/Surface/
//!   Variant_Coverage_Check.rs`.

use std::path::Path;

use Hosted::Stage::{Cache_Status, Why_Rebuilt};
use LibraryMaintain::{
	Gate::{Checks, Generation::At::Outcome_Cache},
	Validate::Select,
};

fn Root() -> std::path::PathBuf { Runtime::Root::Fn::Fn().expect("Land root") }

fn Marker_Count(Root: &Path, Check: &str) -> usize {
	TestSupport::Stage::Marker_Count::Fn(
		Root,
		Outcome_Cache::Namespace,
		&Outcome_Cache::Slot(Check, "outcome"),
	)
}

#[test]
fn VariantCoverageCheckCompleteInputsAndOutcomeCache() {
	let _Serial = TestSupport::Serial::Fn();

	let Root =
		TestSupport::Scratch::Dir::Fn("land-gate-variant-coverage", "cache");

	let _Environment = TestSupport::Environment::Cache::Fn(&Root, true);

	let _Recheck =
		TestSupport::Environment::Set::Fn("LAND_GATE_OUTCOME_RECHECK", None);

	for Path in [
		"Element/Maintain/Configuration/Source/Gate/Check/Surface/Variant_Coverage_Check.rs",
		"Element/Maintain/FeatureCore/Source/Registry.rs",
		"Element/Maintain/DeriveTransport/Source/Transport/Fn.rs",
		"Element/Common/Configuration/Source/Surface.rs",
		".config/land/profiles.toml",
	] {
		TestSupport::Scratch::Write::Fn(&Root, Path, "fixture");
	}

	let Declared = Checks::Variant_Coverage_Check_Inputs();

	for Expected in [
		"Element/Maintain/Configuration/Source/Gate/Check/Surface/Variant_Coverage_Check.rs",
		"Element/Maintain/Configuration/Source/FeatureCore",
		"Element/Maintain/FeatureCore/Source",
		"Element/Maintain/Configuration/Source/Build/Resolution/Profile_Descriptor",
		"Element/Maintain/DeriveTransport/Source",
		"Element/Common/Configuration/Source/Surface",
		"Element/Common/Configuration/Source/Surface.rs",
		"Target/Knowledge.redb#DerivedFeatureGraph",
		"Target/Knowledge.redb#Upstream.VSCodeProtocol",
		".config/land/profiles.toml",
	] {
		assert!(
			Declared.iter().any(|Each| *Each == Expected),
			"VariantCoverageCheck inputs must declare {Expected}"
		);
	}

	let First = Checks::Variant_Coverage_Check_Input_Digest(&Root);

	assert!(
		!Checks::Variant_Coverage_Check_Cache_Probe(&Root)
			.expect("probe")
			.Is_Hit()
	);

	assert!(Checks::Variant_Coverage_Check_Cache_Record(&Root));

	assert!(
		Checks::Variant_Coverage_Check_Cache_Probe(&Root)
			.expect("probe")
			.Is_Hit()
	);

	assert_eq!(Marker_Count(&Root, "VariantCoverageCheck"), 1);

	TestSupport::Scratch::Write::Fn(
		&Root,
		".config/land/profiles.toml",
		"edited",
	);

	let Changed = Checks::Variant_Coverage_Check_Input_Digest(&Root);

	assert_ne!(First, Changed, "profile source edit must change the digest");

	let Probe =
		Checks::Variant_Coverage_Check_Cache_Probe(&Root).expect("probe");

	assert!(!Probe.Is_Hit());

	assert_eq!(Probe.Why(), Why_Rebuilt::Input_Changed);

	assert!(Checks::Variant_Coverage_Check_Cache_Record(&Root));

	assert!(Checks::Variant_Coverage_Check_Cache_Invalidate(&Root));

	assert!(
		!Checks::Variant_Coverage_Check_Cache_Probe(&Root)
			.expect("probe")
			.Is_Hit()
	);

	let Disabled =
		TestSupport::Scratch::Dir::Fn("land-gate-variant-coverage", "disabled");

	let _Disabled = TestSupport::Environment::Cache::Fn(&Disabled, false);

	let _Disabled_Recheck =
		TestSupport::Environment::Set::Fn("LAND_GATE_OUTCOME_RECHECK", None);

	TestSupport::Scratch::Write::Fn(
		&Disabled,
		".config/land/profiles.toml",
		"fixture",
	);

	let Disabled_Probe =
		Checks::Variant_Coverage_Check_Cache_Probe(&Disabled).expect("probe");

	assert_eq!(Disabled_Probe.Cache(), Cache_Status::Uncached);

	assert_eq!(Disabled_Probe.Why(), Why_Rebuilt::Cache_Disabled);

	assert!(!Checks::Variant_Coverage_Check_Cache_Record(&Disabled));

	assert_eq!(Marker_Count(&Disabled, "VariantCoverageCheck"), 0);

	let _ = std::fs::remove_dir_all(&Root);

	let _ = std::fs::remove_dir_all(&Disabled);
}

#[test]
fn VariantCoverageCheckSelectedForChangedFiles() {
	let Request = Select::Request {
		Affected: vec![String::from(
			"Element/Maintain/Configuration/Source/Gate/Check/Surface/Variant_Coverage_Check.rs",
		)],

		..Select::Request::default()
	};

	let Plan = Select::Build(&Root(), &Request).expect("variant coverage plan");

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert!(
		Plan.Gates.iter().any(|Each| Each.Name == "VariantCoverageCheck"),
		"gates: {:?}",
		Plan.Gates
	);

	assert!(
		Plan.Gates.iter().any(|Each| {
			Each.Name == "VariantCoverageCheck"
				&& Each
					.Reasons
					.iter()
					.any(|Reason| Reason.contains("Variant_Coverage_Check.rs"))
		}),
		"selection reasons must name the changed check input: {:?}",
		Plan.Gates
	);

	let Feature = Select::Request {
		Affected: vec![String::from(
			"Element/Maintain/Configuration/Source/FeatureCore/ProfileSurfaces.rs",
		)],

		..Select::Request::default()
	};

	let Plan = Select::Build(&Root(), &Feature).expect("feature profile plan");

	assert!(
		Plan.Gates.iter().any(|Each| Each.Name == "VariantCoverageCheck"),
		"FeatureCore changes must select VariantCoverageCheck: {:?}",
		Plan.Gates
	);
}
