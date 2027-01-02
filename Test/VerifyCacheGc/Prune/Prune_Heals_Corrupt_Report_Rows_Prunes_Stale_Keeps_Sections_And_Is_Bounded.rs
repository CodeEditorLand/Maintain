//! # Test::VerifyCacheGc::Prune::Prune_Heals_Corrupt_Report_Rows_Prunes_Stale_Keeps_Sections_And_Is_Bounded: prune heals corrupt report rows, prunes stale slots outside keep, keeps section markers and stays bounded.

/// Prune heals corrupt report rows, prunes stale slots outside keep, keeps section markers and stays bounded.
#[test]
fn Prune_Heals_Corrupt_Report_Rows_Prunes_Stale_Keeps_Sections_And_Is_Bounded()
{
	let _Serial = Serial::Fn();

	let Temp = Temp("prune");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	assert!(Pass(Root, Incremental::Stage_Validate, "Validator_A", "gen-a"));

	assert!(Pass(
		Root,
		Incremental::Stage_Validate,
		"Validator_Old",
		"gen-old"
	));

	assert!(Pass(Root, Incremental::Stage_Gate, "Catalogue", "gen-catalogue"));

	assert!(Pass(Root, Incremental::Stage_Gate, "RemovedGate", "gen-removed"));

	let Section_Identity =
		Identity("maintain-gate", "Maintain.Gate", "gate", "gen-gate-section");

	let Section_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("gate:Catalogue#Outcome"),

		Digest: Hosted::Digest::Bytes::Fn(b"gate-section"),
	}];

	let Section_Output_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Section_Outputs);

	let Section_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Gate",
		&Section_Identity,
		&Section_Output_Digest,
		Section_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,
		Root,
		&Section_Identity,
		&Section_Marker,
	));

	let Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-validate",
		"Corrupt_Slot",
		"producer-corrupt",
		"source-corrupt",
	)
	.expect("corrupt key");

	assert!(
		Manager
			.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	let Missing_Name = "Validator_Report_Missing";

	let Missing_Identity = Identity(
		"maintain-validate",
		Incremental::Stage_Validate,
		Missing_Name,
		"gen-report-missing",
	);

	let Missing_Outputs = vec![Hosted::Stage::Cache::Output {
		At: Incremental::Report_At(Incremental::Stage_Validate, Missing_Name),

		Digest: Hosted::Digest::Bytes::Fn(b"missing report bytes"),
	}];

	let Missing_Output_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Missing_Outputs);

	let Missing_Marker = Hosted::Stage::Cache::Marker::New(
		Incremental::Stage_Validate,
		&Missing_Identity,
		&Missing_Output_Digest,
		Missing_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,
		Root,
		&Missing_Identity,
		&Missing_Marker,
	));

	let Kept_Name = "Validator_Report_Kept";

	let Kept_Bytes = b"verified report bytes";

	let Kept_Digest = Hosted::Digest::Bytes::Fn(Kept_Bytes);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Manager,
		&Kept_Digest,
		Kept_Bytes,
	));

	let Kept_Identity = Identity(
		"maintain-validate",
		Incremental::Stage_Validate,
		Kept_Name,
		"gen-report-kept",
	);

	let Kept_Outputs = vec![Hosted::Stage::Cache::Output {
		At: Incremental::Report_At(Incremental::Stage_Validate, Kept_Name),

		Digest: Kept_Digest.clone(),
	}];

	let Kept_Output_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Kept_Outputs);

	let Kept_Marker = Hosted::Stage::Cache::Marker::New(
		Incremental::Stage_Validate,
		&Kept_Identity,
		&Kept_Output_Digest,
		Kept_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,
		Root,
		&Kept_Identity,
		&Kept_Marker,
	));

	Hosted::Stage::Reset();

	let Active = vec![String::from("Validator_A"), String::from(Kept_Name)];

	let Report = Incremental::Prune(
		Root,
		Incremental::Stage_Validate,
		Some(&Active),
		64,
	);

	assert_eq!(Report.Scanned, 5);

	assert_eq!(Report.Kept, 2);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Corrupt, 2);

	assert_eq!(Report.Failed, 0);

	assert!(
		Report
			.Summary()
			.contains("scanned=5 kept=2 pruned=1 corrupt=2 failed=0")
	);

	let JSON = Report.To_JSON();

	assert_eq!(JSON["schema"], "Land.VerificationCachePrune/1");

	assert_eq!(JSON["scanned"], 5);

	assert_eq!(JSON["kept"], 2);

	assert_eq!(JSON["pruned"], 1);

	assert_eq!(JSON["corrupt"], 2);

	assert_eq!(JSON["failed"], 0);

	assert!(JSON.get("reclaimed_bytes").is_some());

	assert_eq!(
		Names(Root, "maintain-validate"),
		vec![String::from("Validator_A"), String::from(Kept_Name)]
	);

	let Outcomes = Incremental::Outcomes(Root);

	assert!(
		Outcomes.iter().any(|Each| Each.Name == "Validator_A" && Each.Passed)
	);

	assert!(Outcomes.iter().any(|Each| Each.Name == Kept_Name && Each.Passed));

	assert!(!Outcomes.iter().any(|Each| Each.Name == "Validator_Old"));

	assert!(!Outcomes.iter().any(|Each| Each.Name == Missing_Name));

	assert!(!Outcomes.iter().any(|Each| Each.Name == "Corrupt_Slot"));

	assert!(
		Hosted::Stage::Cache::Read_Object(&Manager, &Kept_Digest).is_some()
	);

	assert!(Has_Gate_Section(Root));

	let Records = Hosted::Stage::Read();

	assert!(Records.iter().any(|Each| {
		Each.Stage == "Maintain.Verify.CachePrune"
			&& Each.Changed
			&& Each.Success
	}));

	Hosted::Stage::Reset();

	let Gate_Keep = vec![String::from("Catalogue")];

	let Gate_Report =
		Incremental::Prune(Root, Incremental::Stage_Gate, Some(&Gate_Keep), 64);

	assert_eq!(Gate_Report.Scanned, 2);

	assert_eq!(Gate_Report.Kept, 1);

	assert_eq!(Gate_Report.Pruned, 1);

	assert_eq!(Gate_Report.Corrupt, 0);

	assert_eq!(Gate_Report.Failed, 0);

	assert!(Has_Gate_Section(Root));

	assert_eq!(
		Names(Root, "maintain-gate"),
		vec![String::from("Catalogue"), String::from("gate")]
	);

	assert!(Pass(
		Root,
		Incremental::Stage_Validate,
		"Generator_Slot",
		"old-generator"
	));

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,
			Incremental::Stage_Validate,
			"Generator_Slot",
			"new-generator",
		),
		1
	);

	assert!(Pass(
		Root,
		Incremental::Stage_Validate,
		"Generator_Slot",
		"new-generator"
	));

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,
			Incremental::Stage_Validate,
			"Generator_Slot",
			"new-generator",
		),
		0
	);

	assert_eq!(
		Incremental::Invalidate_Generator(Root, "", "Generator_Slot", "x"),
		0
	);

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,
			Incremental::Stage_Validate,
			"Generator_Slot",
			""
		),
		0
	);

	assert!(
		Incremental::Outcomes(Root)
			.iter()
			.any(|Each| { Each.Name == "Generator_Slot" && Each.Passed })
	);

	assert!(
		Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "Validator_A")
	);

	assert_eq!(
		Incremental::Invalidate(Root, Incremental::Stage_Gate, "Catalogue"),
		1
	);

	assert!(Has_Gate_Section(Root));

	assert_eq!(Names(Root, "maintain-gate"), vec![String::from("gate")]);

	assert!(
		Incremental::Invalidate_Stage(Root, Incremental::Stage_Validate) >= 3
	);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| { Each.Stage == Incremental::Stage_Validate })
	);

	assert!(Pass(Root, "Maintain.Regenerate", "order-check", "gen-regenerate"));

	assert!(Pass(Root, "Maintain.Provenance.Shard", "foundation", "gen-shard"));

	assert!(Pass(Root, "Maintain.Test", "scenario:demo", "gen-test"));

	assert!(!Incremental::Cross_Owner_Changed(&[String::from(
		"Element/Common/Source/A.ts"
	)]));

	for Path in [
		"Element/Maintain/Configuration/Source/Registry.rs",
		"Element/Maintain/Configuration/Source/Ownership/Contract.rs",
		"Element/Maintain/WorkspaceTopology/Source/Library.rs",
		"Element/Maintain/Configuration/Source/Template.rs",
		"Cargo.toml",
		".config/land/build.toml",
	] {
		assert!(
			Incremental::Cross_Owner_Changed(&[String::from(Path)]),
			"cross-owner path {Path}"
		);
	}

	assert_eq!(
		Incremental::Invalidate_Cross_Owner(
			Root,
			&[String::from("Element/Common/Source/A.ts")],
		),
		0
	);

	assert!(
		Incremental::Invalidate_Cross_Owner(
			Root,
			&[String::from(
				"Element/Maintain/Configuration/Source/Registry.rs"
			)],
		) >= 1
	);

	assert!(Incremental::Outcomes(Root).is_empty());

	assert!(Names(Root, "maintain-gate").is_empty());

	assert!(!Has_Gate_Section(Root));

	let Other_Key = Hosted::Cache::Key::Key::Of(
		"maintain-provenance",
		"write",
		"producer-provenance",
		"source-provenance",
	)
	.expect("provenance key");

	assert!(
		Manager
			.Write(&Other_Key, &serde_json::json!({"untouched":true}))
			.is_ok()
	);

	assert!(Pass(Root, Incremental::Stage_Validate, "Cap_A", "gen-cap-a"));

	std::thread::sleep(Duration::from_millis(3));

	assert!(Pass(Root, Incremental::Stage_Validate, "Cap_B", "gen-cap-b"));

	std::thread::sleep(Duration::from_millis(3));

	assert!(Pass(Root, Incremental::Stage_Validate, "Cap_C", "gen-cap-c"));

	assert!(Pass(Root, "Maintain.Test", "scenario:cap-a", "gen-cap-a"));

	std::thread::sleep(Duration::from_millis(3));

	assert!(Pass(Root, "Maintain.Test", "scenario:cap-b", "gen-cap-b"));

	std::thread::sleep(Duration::from_millis(3));

	assert!(Pass(Root, "Maintain.Test", "scenario:cap-c", "gen-cap-c"));

	let Bounded = Incremental::Prune(Root, "", None, 2);

	assert_eq!(Bounded.Scanned, 6);

	assert_eq!(Bounded.Kept, 4);

	assert_eq!(Bounded.Pruned, 2);

	assert_eq!(Bounded.Corrupt, 0);

	assert_eq!(Bounded.Failed, 0);

	assert_eq!(
		Names(Root, "maintain-validate"),
		vec![String::from("Cap_B"), String::from("Cap_C")]
	);

	assert_eq!(
		Names(Root, "maintain-test"),
		vec![String::from("scenario:cap-b"), String::from("scenario:cap-c")]
	);

	assert_eq!(Names(Root, "maintain-provenance"), vec![String::from("write")]);

	assert_eq!(
		Incremental::Namespace_For_Stage("TypeScriptValidity"),
		"maintain-typescript-validity"
	);

	assert_eq!(
		Incremental::Namespace_For_Stage("Maintain.Test"),
		"maintain-test"
	);

	assert!(Incremental::Is_Verification_Namespace("maintain-test"));

	assert!(!Incremental::Is_Verification_Namespace("maintain-provenance"));

	assert_eq!(Incremental::Maximum_Entries, 4096);

	assert!(Incremental::Verification_Namespaces.contains(&"maintain-test"));

	assert!(!Incremental::Cross_Owner_Prefixes.is_empty());
}

use std::time::Duration;

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Serial};

use crate::Support::Has_Gate_Section::Fn as Has_Gate_Section;
use crate::Support::Identity::Fn as Identity;
use crate::Support::Names::Fn as Names;
use crate::Support::Pass::Fn as Pass;
use crate::Support::Temp::Fn as Temp;
