//! # Test::Gate::Gate::Variant_Coverage: VariantCoverageCheck changed-file selection
//!
//! ## Contract
//!
//! - `VariantCoverageCheckSelectedForChangedFiles`: a changed check source or
//!   FeatureCore/ProfileSurfaces file selects the named `VariantCoverageCheck`
//!   gate with explicit reasons.
//!
//! ## Limits
//!
//! - Matrix metadata and selection plan only; the check behavior stays with its owner.

use LibraryMaintain::Validate::Select;

fn Root() -> std::path::PathBuf { Runtime::Root::Fn::Fn().expect("Land root") }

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

