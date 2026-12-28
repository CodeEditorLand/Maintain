//! # DecisionPolicy::Tests: pure derivation, validation and render tests
//!
//! ## Contract
//!
//! - `Fixture()` writes the FeatureCore projection into an OS temp directory
//!   only; no test writes under the repository root or invokes an external
//!   tool.
//! - Tests cover the non-duplicated families (operation classes, features,
//!   capabilities, profile capabilities), absence of RPC ownership rows,
//!   summary counts, provenance/reason presence, validation rejection of empty
//!   provenance/key drift/summary drift, deterministic digest and the generated
//!   TypeScript/Rust projections with no JSON artifact.
//!
//! ## Limits
//!
//! - The real FeatureCore derivation (96 profiles / 83 features / 33
//!   capabilities) is exercised by the catalog gate after rebuild (`Maintain
//!   DecisionPolicy --Check`), not here.

use super::{
	Derive::{Digest_Of, Fn, Validate_Fn},
	Model::Output,
	Policy,
	Render,
};

fn Fixture() -> std::path::PathBuf {
	let Dir = std::env::temp_dir()
		.join(format!("land-decision-policy-test-{}", std::process::id()));

	std::fs::create_dir_all(Dir.join(".config/land/generated/feature-core"))
		.expect("create feature-core directory");

	let FeatureCore = serde_json::json!({
		"Features":[
			{
				"ID":"FeatureCore",
				"Strategy":"UpstreamTypeScriptShim",
				"Summary":"Unified feature-core umbrella"
			}
		],
		"Capabilities":[
			{
				"ID":"Tier.IPC",
				"Default":"Mountain",
				"Summary":"IPC transport tier"
			}
		],
		"Profiles":[
			{
				"Profile":"debug-bundled",
				"Capabilities":{
					"Tier.IPC":"Mountain",
					"Auth":"Node"
				}
			}
		]
	});

	std::fs::write(
		Dir.join(".config/land/generated/feature-core/FeatureCore.json"),
		serde_json::to_string(&FeatureCore).expect("serialize feature core"),
	)
	.expect("write feature core");

	Dir
}

fn Cleanup(Dir:&std::path::Path) { let _ = std::fs::remove_dir_all(Dir); }

#[test]
fn Fn_Derives_Only_Non_Duplicated_Families() {
	let Dir = Fixture();

	let Output = Fn(&Dir).expect("derive fixture");

	assert_eq!(Output.Schema, super::Model::Schema);

	assert_eq!(Output.Domain, super::Model::Domain);

	assert_eq!(
		Output.Decisions.get("Feature/FeatureCore").expect("feature row").Value,
		"UpstreamTypeScriptShim"
	);

	assert_eq!(
		Output
			.Decisions
			.get("Capability/Tier.IPC")
			.expect("capability row")
			.Value,
		"Mountain"
	);

	assert_eq!(
		Output
			.Decisions
			.get("ProfileCapability/debug-bundled.Auth")
			.expect("profile capability row")
			.Value,
		"Node"
	);

	assert_eq!(
		Output
			.Decisions
			.get("OperationClass/Rpc.Request")
			.expect("operation class row")
			.Value,
		"TimeoutMs=15000;RetryMs=0"
	);

	assert!(
		!Output.Decisions.keys().any(|Each| Each.contains("RpcOwner")),
		"RPC ownership must not be duplicated here; MainThreadProtocol.ts owns it"
	);

	assert!(
		!Output.Decisions.values().any(|Each| Each.Kind == "RpcOwner"),
		"no RpcOwner decision rows"
	);

	for Row in Output.Decisions.values() {
		assert!(!Row.Reason.trim().is_empty(), "empty reason {}", Row.Key);

		assert!(
			!Row.Provenance.trim().is_empty(),
			"empty provenance {}",
			Row.Key
		);
	}

	assert_eq!(
		Output.Summary.OperationClasses,
		Policy::Operation_Classes.len()
	);

	assert_eq!(Output.Summary.Features, 1);

	assert_eq!(Output.Summary.Capabilities, 1);

	assert_eq!(Output.Summary.ProfileCapabilities, 2);

	assert_eq!(Output.Summary.Total, Output.Decisions.len());

	assert_eq!(Output.Findings, Vec::new());

	Cleanup(&Dir);
}

#[test]
fn Validate_Rejects_Empty_Provenance_Key_Drift_And_Summary_Drift() {
	let Dir = Fixture();

	let mut Output = Fn(&Dir).expect("derive fixture");

	Output
		.Decisions
		.get_mut("Feature/FeatureCore")
		.expect("feature row")
		.Provenance
		.clear();

	let Findings = Validate_Fn(&Output);

	assert!(Findings.iter().any(|Each| {
		Each.Code == "decision-empty-provenance" && Each.Severity == "Error"
	}));

	let mut Output = Fn(&Dir).expect("derive fixture");

	Output.Summary.Total += 1;

	let Findings = Validate_Fn(&Output);

	assert!(Findings.iter().any(|Each| {
		Each.Code == "decision-summary-drift" && Each.Severity == "Error"
	}));

	let mut Output = Fn(&Dir).expect("derive fixture");

	let Row =
		Output.Decisions.remove("Feature/FeatureCore").expect("feature row");

	Output.Decisions.insert(String::from("Feature/WrongKey"), Row);

	let Findings = Validate_Fn(&Output);

	assert!(Findings.iter().any(|Each| {
		Each.Code == "decision-key-drift" && Each.Severity == "Error"
	}));

	Cleanup(&Dir);
}

#[test]
fn Digest_And_Render_Are_Deterministic_With_Typed_Projections_Only() {
	let Dir = Fixture();

	let First = Fn(&Dir).expect("derive fixture");

	let Second = Fn(&Dir).expect("derive fixture");

	assert_eq!(First.Digest, Second.Digest);

	assert_eq!(Digest_Of(&First), First.Digest);

	assert_eq!(First.Digest.len(), 64);

	assert_eq!(First.Decisions, Second.Decisions);

	let Round:Output = serde_json::from_str(
		&serde_json::to_string(&First).expect("encode cache"),
	)
	.expect("decode cache");

	assert_eq!(Round, First);

	let TS = Render::TypeScript(&First);

	assert!(TS.contains("Generated by Maintain DecisionPolicy"));

	assert!(TS.contains("decision-policy/2"));

	assert!(TS.contains("LookupOperationClass"));

	assert!(TS.contains(
		"\"Rpc.Request\": { TimeoutMilliseconds: 15000, RetryMilliseconds: 0"
	));

	assert!(TS.contains("FeatureDefaults"));

	assert!(TS.contains("CapabilityDefaults"));

	assert!(TS.contains("ProfileCapabilities"));

	assert!(!TS.contains("RpcOwnership"));

	assert!(!TS.contains("RpcOwner"));

	let Rust = Render::Rust(&First);

	assert!(Rust.contains("Generated by Maintain DecisionPolicy"));

	assert!(Rust.contains("pub fn Operation_Timeout_Milliseconds"));

	assert!(Rust.contains("pub fn Operation_Retry_Milliseconds"));

	assert!(Rust.contains("(\"Rpc.Request\", 15000, 0,"));

	assert!(Rust.contains("FEATURE_STRATEGIES"));

	assert!(Rust.contains("CAPABILITY_DEFAULTS"));

	assert!(Rust.contains("PROFILE_CAPABILITIES"));

	assert!(!Rust.contains("RPC_OWNERS"));

	assert!(!Rust.contains("Rpc_Owner"));

	let Artifacts =
		Render::Artifacts(&super::Derive::Input::New(Dir.clone()), &First);

	assert_eq!(Artifacts.len(), 2);

	assert!(Artifacts.iter().all(|Each| {
		!Each.Path.extension().is_some_and(|Extension| Extension == "json")
	}));

	assert!(Artifacts[0].Path.ends_with("DecisionPolicy.ts"));

	assert!(Artifacts[1].Path.ends_with("DecisionPolicy.rs"));

	assert_eq!(Render::TypeScript(&Second), TS);

	assert_eq!(Render::Rust(&Second), Rust);

	Cleanup(&Dir);
}

#[test]
fn Operation_Class_Exceptions_Are_Unique_And_Complete() {
	assert_eq!(Policy::Operation_Classes.len(), 17);

	let mut Classes:Vec<&str> =
		Policy::Operation_Classes.iter().map(|Each| Each.Class).collect();

	Classes.sort_unstable();

	let Before = Classes.len();

	Classes.dedup();

	assert_eq!(Classes.len(), Before, "duplicate operation class");

	for Each in Policy::Operation_Classes {
		assert!(Each.Timeout_Milliseconds > 0 || Each.Retry_Milliseconds > 0);

		assert!(!Each.Reason.trim().is_empty());
	}

	let Rows = Policy::Operation_Class_Decisions();

	assert_eq!(Rows.len(), Policy::Operation_Classes.len());
}
