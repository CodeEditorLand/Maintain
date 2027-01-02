//! # Test::VerifyCacheGc::Marker::Invalid_Identity_Report_And_Scenario_Markers_Are_Corrupt_While_Gate_Section_Stays: invalid-identity report and scenario markers are corrupt while the gate section stays.

/// Invalid-identity report and scenario markers are corrupt while the gate section stays.
#[test]
fn Invalid_Identity_Report_And_Scenario_Markers_Are_Corrupt_While_Gate_Section_Stays()
 {
	let _Serial = Serial::Fn();

	let Temp = Temp("invalid-identity-report-scenario");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	// A generic report row with an incomplete identity (empty configuration)
	// and a stored hash-valid report object is never listed by Outcomes and is
	// healed by prune.
	let Bad_Report_Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-validate",
		"Invalid_Report",
		"gen-report",
	)
	.With_Input("input");

	let Report_Bytes = b"invalid identity report bytes";

	let Report_Digest = Hosted::Digest::Bytes::Fn(Report_Bytes);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Manager,
		&Report_Digest,
		Report_Bytes,
	));

	let Report_Outputs = vec![Hosted::Stage::Cache::Output {
		At: Incremental::Report_At("Maintain.Validate", "Invalid_Report"),

		Digest: Report_Digest,
	}];

	let Report_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Validate",
		&Bad_Report_Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&Report_Outputs),
		Report_Outputs,
	);

	let Report_Key = Hosted::Cache::Key::Key::Of(
		"maintain-validate",
		"Invalid_Report",
		"producer-invalid",
		"source-invalid",
	)
	.expect("invalid report key");

	assert!(Manager.Write(&Report_Key, &Report_Marker).is_ok());

	// A real scenario two-output marker overwritten with an incomplete identity
	// (empty input digest) but a valid passing ScenarioReport payload object.
	let Overrides = bbtree::unsync::BBTreeMap::new();

	Scratch::Write::Fn(
		Root,
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoB.toml",
		"Schema = \"land.scenario-runner.scenario/1\"\nID = \"repo-scenario-b\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}]' }\n",
	);

	let RepoB = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoB.toml",
	);

	let Run_Result = ::Scenario::Runner::Entry::Run::Fn(
		Root,
		RepoB.to_str().expect("scenario path"),
		false,
		&Overrides,
	)
	.expect("scenario run");

	assert_eq!(Run_Result.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Real_Entry = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-b"
		})
		.expect("real scenario entry");

	let Real_Marker = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
		Real_Entry.Payload,
	)
	.expect("real scenario marker");

	let Scenario_Digest = Real_Marker.Outputs[1].Digest.clone();

	let Bad_Scenario_Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-test",
		"scenario:repo-scenario-b",
		"gen-scenario",
	)
	.With_Configuration("config");

	let Scenario_Outputs = vec![
		Incremental::Pass_Output("Maintain.Test", "scenario:repo-scenario-b"),
		Hosted::Stage::Cache::Output {
			At: ::Scenario::Cache::Report_At("scenario:repo-scenario-b"),

			Digest: Scenario_Digest,
		},
	];

	let Bad_Scenario_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Test",
		&Bad_Scenario_Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&Scenario_Outputs),
		Scenario_Outputs,
	);

	let Scenario_Key = Hosted::Cache::Key::Key::Of(
		"maintain-test",
		"scenario:repo-scenario-b",
		"producer-invalid",
		"source-invalid",
	)
	.expect("invalid scenario key");

	assert!(Manager.Write(&Scenario_Key, &Bad_Scenario_Marker).is_ok());

	// A valid gate outcome section marker is not a verification row and must
	// survive the identity-validity check.
	let Section_Identity =
		Identity("maintain-gate", "Maintain.Gate", "gate", "gen-gate-section");

	let Section_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("gate:Catalogue#Outcome"),

		Digest: Hosted::Digest::Bytes::Fn(b"gate-section"),
	}];

	let Section_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Gate",
		&Section_Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&Section_Outputs),
		Section_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,
		Root,
		&Section_Identity,
		&Section_Marker,
	));

	assert!(Incremental::Outcomes(Root).is_empty());

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	let Report = Incremental::Prune(Root, "", None, 64);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Corrupt, 2);

	assert_eq!(Report.Pruned, 0);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-validate"
			&& Each.Scanned == 1
			&& Each.Corrupt == 1
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Scanned == 1
			&& Each.Corrupt == 1
	}));

	assert!(
		!Report
			.Namespaces
			.iter()
			.any(|Each| { Each.Namespace == "maintain-gate" })
	);

	assert!(Names(Root, "maintain-validate").is_empty());

	assert!(Names(Root, "maintain-test").is_empty());

	assert!(Has_Gate_Section(Root));

	assert!(
		Hosted::Stage::Read()
			.iter()
			.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
	);
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Has_Gate_Section::Fn as Has_Gate_Section;
use crate::Support::Identity::Fn as Identity;
use crate::Support::Names::Fn as Names;
use crate::Support::Temp::Fn as Temp;
