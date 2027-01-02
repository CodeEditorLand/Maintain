//! # Derivation::TestBuild::Stamp: one public test-build contract leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `TestBuild::Stamp` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Derivation::TestBuild` router; contract behavior is unchanged.

/// Fill the canonical provenance fields of one test-build contract certificate.
pub fn Fn(Root: &Path, Output: &Output, Certificate: &mut Certificate) {
	Hosted::Provenance::Emit::Attach(&Provenance_Generator(), Certificate);

	Certificate.Inputs = ::Generator::Provenance::Digest::Declared::Inputs::Fn(Root, Inputs);

	Certificate.Outputs = Vec::new();

	Certificate.Findings = Output
		.Problems
		.iter()
		.map(|Problem| {
			Finding::New(
				Domain_ID,
				Severity::Error,
				"test-build-contract",
				Problem.clone(),
				None,
			)
		})
		.collect();

	let Harness_Ok =
		Output.Harness_Files > 0 && Problems_Without(Output, &["harness-"]);

	let Dependencies_Ok = Problems_Without(
		Output,
		&[
			"package-json-",
			"test-dependency-",
			"test-script-",
			"test-lifecycle-",
		],
	);

	let Applicability_Ok = Problems_Without(Output, &["applicability-"]);

	let Defaults_Ok = Problems_Without(Output, &["default-"]);

	let Programs_Ok = Output.Test_Programs > 0
		&& Problems_Without(Output, &["test-program-"]);

	Certificate.Invariants = vec![
		Invariant {
			ID: String::from("ContractConsistent"),

			Ok: Output.Problems.is_empty(),

			Detail: format!(
				"problems={} harnessFiles={} testDevDependencies={} \
				 testScripts={} applicabilityRules={}",
				Output.Problems.len(),
				Output.Harness_Files,
				Output.Test_Dev_Dependencies,
				Output.Test_Scripts,
				Output.Applicability_Rules
			),
		},
		Invariant {
			ID: String::from("HarnessAssetsComplete"),

			Ok: Harness_Ok,

			Detail: format!(
				"staged={} vendor={} required={}",
				Output.Harness_Files,
				Output.Harness_Vendor_Files,
				REQUIRED_HARNESS.len()
			),
		},
		Invariant {
			ID: String::from("TestDependenciesPinned"),

			Ok: Dependencies_Ok,

			Detail: format!(
				"pinned={} required={} scripts={} requiredScripts={}",
				Output.Test_Dev_Dependencies,
				TEST_DEV_DEPENDENCIES.len(),
				Output.Test_Scripts,
				TEST_SCRIPTS.len()
			),
		},
		Invariant {
			ID: String::from("ApplicabilityOverlayValid"),

			Ok: Applicability_Ok,

			Detail: format!(
				"rules={} titles={} classes={}",
				Output.Applicability_Rules,
				Output.Applicability_Titles,
				APPLICABILITY_CLASSES.len()
			),
		},
		Invariant {
			ID: String::from("DefaultsAligned"),

			Ok: Defaults_Ok,

			Detail: String::from(
				"Maintain DEFAULT_ROOTS/DEFAULT_HARNESS_REL vs Rest \
				 Roots::Const/Harness default",
			),
		},
		Invariant {
			ID: String::from("TestProgramsDefaultOff"),

			Ok: Programs_Ok,

			Detail: format!(
				"programs={} schema={} restBuild={}",
				Output.Test_Programs,
				Test_Program_Schema,
				Rest_Build_Program_ID
			),
		},
	];

	let mut Metadata: BBTreeMap<String, serde_json::Value> = BBTreeMap::new();

	Metadata.insert(
		String::from("Evidence"),
		serde_json::json!("AuthoredContractSourcesOnly"),
	);

	Metadata.insert(
		String::from("BehaviouralSuitesExecuted"),
		serde_json::json!(false),
	);

	Metadata.insert(
		String::from("ApplicabilitySchema"),
		serde_json::json!(Applicability_Schema),
	);

	Metadata.insert(
		String::from("HarnessFiles"),
		serde_json::json!(Output.Harness_Files),
	);

	Metadata.insert(
		String::from("HarnessVendorFiles"),
		serde_json::json!(Output.Harness_Vendor_Files),
	);

	Metadata.insert(
		String::from("TestDevDependencies"),
		serde_json::json!(Output.Test_Dev_Dependencies),
	);

	Metadata.insert(
		String::from("TestScripts"),
		serde_json::json!(Output.Test_Scripts),
	);

	Metadata.insert(
		String::from("ApplicabilityRules"),
		serde_json::json!(Output.Applicability_Rules),
	);

	Metadata.insert(
		String::from("ApplicabilityTitles"),
		serde_json::json!(Output.Applicability_Titles),
	);

	Metadata.insert(
		String::from("TestPrograms"),
		serde_json::json!(Output.Test_Programs),
	);

	Metadata.insert(
		String::from("TestProgramSchema"),
		serde_json::json!(Test_Program_Schema),
	);

	Metadata
		.insert(String::from("Problems"), serde_json::json!(Output.Problems));

	Certificate.Metadata = Metadata;
}


use super::Provenance_Generator::Fn as Provenance_Generator;
use super::Problems_Without::Fn as Problems_Without;
use super::Domain_ID::Const as Domain_ID;
use super::Test_Program_Schema::Const as Test_Program_Schema;
use super::Rest_Build_Program_ID::Const as Rest_Build_Program_ID;
use super::Applicability_Schema::Const as Applicability_Schema;
use super::Inputs::Const as Inputs;
use super::Required_Harness::Const as REQUIRED_HARNESS;
use super::Test_Dev_Dependencies::Const as TEST_DEV_DEPENDENCIES;
use super::Test_Scripts::Const as TEST_SCRIPTS;
use super::Applicability_Classes::Const as APPLICABILITY_CLASSES;
use super::Output::Struct as Output;

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Hosted::{
	Certificate::Invariant,
	Derivation::{
		Artifact,
		Certificate,
		Context,
		Domain as DerivationDomain,
		Error,
		Finding,
		Fingerprint,
		Machine,
		Severity,
	},
};
