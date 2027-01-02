//! # Test::VerifyCacheGc::Scenario::Scenario_Foreign_Report_Payload_Is_Corrupt_And_Healed: a foreign scenario report payload is corrupt and healed.

/// A foreign scenario report payload is corrupt and healed.
#[test]
fn Scenario_Foreign_Report_Payload_Is_Corrupt_And_Healed() {
	let _Serial = Serial::Fn();

	let Temp = Temp("scenario-foreign-payload");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Overrides = bbtree::unsync::BBTreeMap::new();

	let Scenario_Text = "Schema = \"land.scenario-runner.scenario/1\"\nID = \"repo-scenario-foreign\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}]' }\n";

	Scratch::Write::Fn(
		Root,
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoForeign.toml",
		Scenario_Text,
	);

	let Path = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoForeign.toml",
	);

	let Path_Str = Path.to_str().expect("scenario path");

	let Run =
		::Scenario::Runner::Entry::Run::Fn(Root, Path_Str, false, &Overrides)
			.expect("scenario run");

	assert_eq!(Run.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Marker = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-foreign"
		})
		.expect("scenario marker entry");

	let Marker =
		serde_json::from_value::<Hosted::Stage::Cache::Marker>(Marker.Payload)
			.expect("scenario marker decode");

	let Original_Bytes =
		Hosted::Stage::Cache::Read_Object(&Manager, &Marker.Outputs[1].Digest)
			.expect("scenario report object");

	assert!(
		::Scenario::Cache::Decode_Current(
			"scenario:repo-scenario-foreign",
			&Original_Bytes,
		)
		.is_some()
	);

	assert!(
		::Scenario::Cache::Decode_Current(
			"scenario:other-scenario",
			&Original_Bytes,
		)
		.is_none()
	);

	let mut Payload: serde_json::Value =
		serde_json::from_slice(&Original_Bytes)
			.expect("scenario report payload");

	Payload["Report"]["scenario"]["id"] =
		serde_json::json!("repo-scenario-other");

	let Foreign_Bytes =
		serde_json::to_vec(&Payload).expect("foreign scenario payload");

	assert!(
		::Scenario::Cache::Decode_Current(
			"scenario:repo-scenario-foreign",
			&Foreign_Bytes,
		)
		.is_none()
	);

	assert!(
		::Scenario::Cache::Decode_Current(
			"scenario:repo-scenario-other",
			&Foreign_Bytes,
		)
		.is_some()
	);

	let Foreign_Digest = Hosted::Digest::Bytes::Fn(&Foreign_Bytes);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Manager,
		&Foreign_Digest,
		&Foreign_Bytes,
	));

	let Foreign_Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-test",
		"scenario:repo-scenario-foreign",
		&Marker.Generator,
	)
	.With_Input(&Marker.Input_Digest)
	.With_Configuration(&Marker.Configuration_Digest);

	let Foreign_Outputs = vec![
		Incremental::Pass_Output(
			"Maintain.Test",
			"scenario:repo-scenario-foreign",
		),
		Hosted::Stage::Cache::Output {
			At: ::Scenario::Cache::Report_At("scenario:repo-scenario-foreign"),

			Digest: Foreign_Digest.clone(),
		},
	];

	let Foreign_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Test",
		&Foreign_Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&Foreign_Outputs),
		Foreign_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,
		Root,
		&Foreign_Identity,
		&Foreign_Marker,
	));

	assert!(Incremental::Outcomes(Root).iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-foreign" && !Each.Passed
	}));

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	let Pruned = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(Pruned.Corrupt >= 1);

	assert_eq!(Pruned.Failed, 0);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-foreign")
	);

	assert!(
		Hosted::Stage::Cache::Read_Object(&Manager, &Foreign_Digest).is_none()
	);

	let Healed =
		::Scenario::Runner::Entry::Run::Fn(Root, Path_Str, false, &Overrides)
			.expect("healed scenario run");

	assert_eq!(Healed.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	assert_eq!(
		Healed.Report.Scenario.as_ref().map(|Each| Each.ID.as_str()),
		Some("repo-scenario-foreign")
	);

	assert!(Incremental::Outcomes(Root).iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-foreign" && Each.Passed
	}));

	let Healed_Marker = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-foreign"
		})
		.expect("healed scenario marker entry");

	let Healed_Marker = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
		Healed_Marker.Payload,
	)
	.expect("healed scenario marker decode");

	let Healed_Bytes = Hosted::Stage::Cache::Read_Object(
		&Manager,
		&Healed_Marker.Outputs[1].Digest,
	)
	.expect("healed scenario report object");

	assert!(
		::Scenario::Cache::Decode_Current(
			"scenario:repo-scenario-foreign",
			&Healed_Bytes,
		)
		.is_some()
	);

	assert_ne!(Healed_Marker.Outputs[1].Digest, Foreign_Digest);
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
