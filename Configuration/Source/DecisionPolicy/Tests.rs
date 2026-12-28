//! # DecisionPolicy::Tests: pure classification, derivation and render tests
//!
//! ## Contract
//!
//! - `Fixture()` writes the three upstream inputs (protocol fact, channel fact,
//!   FeatureCore projection) into an OS temp directory only; no test writes
//!   under the repository root or invokes an external tool.
//! - Tests cover the classification rules, total row coverage, summary counts,
//!   provenance/reason presence, strict-vs-non-strict validation, duplicate and
//!   empty-provenance rejection, deterministic digest and the generated
//!   TypeScript/Rust/JSON renderings.
//!
//! ## Limits
//!
//! - The real 89-channel / 565-method derivation is exercised by the catalog
//!   gate after rebuild (`Maintain DecisionPolicy --Check`), not here.

use super::{
	Derive::{Digest_Of, Fn, Validate_Fn},
	Model::{Decision, Output},
	Policy,
	Render,
};

fn Fixture() -> std::path::PathBuf {
	let Dir = std::env::temp_dir()
		.join(format!("land-decision-policy-test-{}", std::process::id()));

	let Fact = Dir.join("Element/Rest/Generated/Fact");

	std::fs::create_dir_all(&Fact).expect("create fact directory");

	std::fs::create_dir_all(Dir.join(".config/land/generated/feature-core"))
		.expect("create feature-core directory");

	let Protocol = serde_json::json!({
		"protocol":{
			"channels":{
				"MainThreadLanguageFeatures":{
					"methods":{
						"$registerHoverProvider":{},
						"$unregister":{},
						"$emitCodeLensEvent":{},
						"$provideHover":{}
					}
				},
				"MainThreadStatusBar":{
					"methods":{
						"$setEntry":{},
						"$disposeEntry":{}
					}
				}
			}
		}
	});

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
		Fact.join("vscode-protocol.json"),
		serde_json::to_string(&Protocol).expect("serialize protocol"),
	)
	.expect("write protocol fact");

	std::fs::write(Fact.join("channels.json"), "[]")
		.expect("write channel fact");

	std::fs::write(
		Dir.join(".config/land/generated/feature-core/FeatureCore.json"),
		serde_json::to_string(&FeatureCore).expect("serialize feature core"),
	)
	.expect("write feature core");

	Dir
}

fn Cleanup(Dir:&std::path::Path) { let _ = std::fs::remove_dir_all(Dir); }

fn Find<'A>(Output:&'A Output, Kind:&str, Key:&str) -> &'A Decision {
	Output
		.Decisions
		.iter()
		.find(|Each| Each.Kind == Kind && Each.Key == Key)
		.unwrap_or_else(|| panic!("missing decision {Kind} {Key}"))
}

#[test]
fn Classify_Total_For_Stock_Provider_Event_And_Unclassified() {
	assert_eq!(
		Policy::Classify_Rpc_Owner(
			"MainThreadLanguageFeatures",
			"$registerHoverProvider"
		)
		.0,
		"StockRenderer"
	);

	assert_eq!(
		Policy::Classify_Rpc_Owner("MainThreadLanguageFeatures", "$unregister")
			.0,
		"StockRenderer"
	);

	assert_eq!(
		Policy::Classify_Rpc_Owner(
			"MainThreadLanguageFeatures",
			"$emitCodeLensEvent"
		)
		.0,
		"Split"
	);

	assert_eq!(
		Policy::Classify_Rpc_Owner(
			"MainThreadLanguageFeatures",
			"$provideHover"
		)
		.0,
		"Mountain"
	);

	assert_eq!(
		Policy::Classify_Rpc_Owner("MainThreadDiagnostics", "$changeMany").0,
		"StockRenderer"
	);

	assert_eq!(
		Policy::Classify_Rpc_Owner("MainThreadDecorations", "$onDidChange").0,
		"StockRenderer"
	);

	let Unclassified =
		Policy::Classify_Rpc_Owner("MainThreadStatusBar", "$setEntry");

	assert_eq!(Unclassified.0, "Unclassified");

	assert!(!Unclassified.3);
}

#[test]
fn Fn_Derives_Every_Family_With_Provenance_And_Reason() {
	let Dir = Fixture();

	let Output = Fn(&Dir).expect("derive fixture");

	assert_eq!(Output.Schema, super::Model::Schema);

	assert_eq!(Output.Domain, super::Model::Domain);

	assert_eq!(
		Find(
			&Output,
			"RpcOwner",
			"MainThreadLanguageFeatures.registerHoverProvider"
		)
		.Value,
		"StockRenderer"
	);

	assert!(
		Find(
			&Output,
			"RpcOwner",
			"MainThreadLanguageFeatures.registerHoverProvider"
		)
		.Classified
	);

	assert_eq!(
		Find(
			&Output,
			"RpcOwner",
			"MainThreadLanguageFeatures.emitCodeLensEvent"
		)
		.Value,
		"Split"
	);

	assert_eq!(
		Find(&Output, "RpcOwner", "MainThreadLanguageFeatures.provideHover")
			.Value,
		"Mountain"
	);

	let Statusbar = Find(&Output, "RpcOwner", "MainThreadStatusBar.setEntry");

	assert_eq!(Statusbar.Value, "Unclassified");

	assert!(!Statusbar.Classified);

	assert!(Statusbar.Provenance.contains(
		"vscode-protocol.json#protocol.channels.MainThreadStatusBar.methods.$setEntry"
	));

	assert_eq!(
		Find(&Output, "Feature", "FeatureCore").Value,
		"UpstreamTypeScriptShim"
	);

	assert_eq!(Find(&Output, "Capability", "Tier.IPC").Value, "Mountain");

	assert_eq!(
		Find(&Output, "ProfileCapability", "debug-bundled.Auth").Value,
		"Node"
	);

	assert_eq!(
		Find(&Output, "OperationClass", "Rpc.Request").Value,
		"TimeoutMs=15000;RetryMs=0"
	);

	for Row in &Output.Decisions {
		assert!(!Row.Reason.trim().is_empty(), "empty reason {}", Row.Key);

		assert!(
			!Row.Provenance.trim().is_empty(),
			"empty provenance {}",
			Row.Key
		);
	}

	assert_eq!(Output.Summary.RpcMethods, 6);

	assert_eq!(Output.Summary.RpcStockRenderer, 2);

	assert_eq!(Output.Summary.RpcMountain, 1);

	assert_eq!(Output.Summary.RpcSplit, 1);

	assert_eq!(Output.Summary.RpcUnclassified, 2);

	assert_eq!(
		Output.Summary.OperationClasses,
		Policy::Operation_Classes.len()
	);

	assert_eq!(Output.Summary.Features, 1);

	assert_eq!(Output.Summary.Capabilities, 1);

	assert_eq!(Output.Summary.ProfileCapabilities, 2);

	assert_eq!(Output.Summary.Total, Output.Decisions.len());

	assert_eq!(Output.Summary.Unclassified, 2);

	Cleanup(&Dir);
}

#[test]
fn Validate_Rejects_Unclassified_Only_When_Strict() {
	let Dir = Fixture();

	let Output = Fn(&Dir).expect("derive fixture");

	let Non_Strict = Validate_Fn(&Output, false);

	assert!(Non_Strict.iter().any(|Each| {
		Each.Code == "decision-unclassified" && Each.Severity == "Note"
	}));

	assert!(!Non_Strict.iter().any(|Each| Each.Severity == "Error"));

	let Strict = Validate_Fn(&Output, true);

	assert!(Strict.iter().any(|Each| {
		Each.Code == "decision-unclassified" && Each.Severity == "Error"
	}));

	Cleanup(&Dir);
}

#[test]
fn Validate_Rejects_Duplicate_And_Empty_Provenance() {
	let Dir = Fixture();

	let mut Output = Fn(&Dir).expect("derive fixture");

	let Duplicate = Output.Decisions[0].clone();

	Output.Decisions.push(Duplicate);

	let Findings = Validate_Fn(&Output, false);

	assert!(Findings.iter().any(|Each| {
		Each.Code == "decision-duplicate" && Each.Severity == "Error"
	}));

	assert!(Findings.iter().any(|Each| {
		Each.Code == "decision-summary-drift" && Each.Severity == "Error"
	}));

	Output.Decisions.pop();

	Output.Decisions[0].Provenance.clear();

	let Findings = Validate_Fn(&Output, false);

	assert!(Findings.iter().any(|Each| {
		Each.Code == "decision-empty-provenance" && Each.Severity == "Error"
	}));

	Cleanup(&Dir);
}

#[test]
fn Digest_And_Render_Are_Deterministic() {
	let Dir = Fixture();

	let First = Fn(&Dir).expect("derive fixture");

	let Second = Fn(&Dir).expect("derive fixture");

	assert_eq!(First.Digest, Second.Digest);

	assert_eq!(Digest_Of(&First), First.Digest);

	assert_eq!(First.Digest.len(), 64);

	assert_eq!(First.Decisions, Second.Decisions);

	let JSON = Render::JSON(&First);

	assert!(JSON.ends_with('\n'));

	let Round:Output = serde_json::from_str(&JSON).expect("round-trip JSON");

	assert_eq!(Round, First);

	let TS = Render::TypeScript(&First);

	assert!(TS.contains("Generated by Maintain DecisionPolicy"));

	assert!(TS.contains("LookupRpcOwnership"));

	assert!(
		TS.contains("\"MainThreadLanguageFeatures.registerHoverProvider\"")
	);

	assert!(TS.contains(
		"\"Rpc.Request\": { TimeoutMilliseconds: 15000, RetryMilliseconds: 0"
	));

	let Rust = Render::Rust(&First);

	assert!(Rust.contains("Generated by Maintain DecisionPolicy"));

	assert!(
		Rust.contains("pub fn Rpc_Owner(Key:&str) -> Option<&'static str>")
	);

	assert!(Rust.contains("pub fn Operation_Timeout_Milliseconds"));

	assert!(Rust.contains("(\"Rpc.Request\", 15000, 0,"));

	let Artifacts =
		Render::Artifacts(&super::Derive::Input::New(Dir.clone()), &First);

	assert_eq!(Artifacts.len(), 3);

	assert_eq!(Render::JSON(&Second), JSON);

	Cleanup(&Dir);
}
