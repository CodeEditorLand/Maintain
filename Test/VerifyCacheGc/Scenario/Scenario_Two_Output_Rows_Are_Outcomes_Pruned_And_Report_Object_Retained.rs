//! # Test::VerifyCacheGc::Scenario::Scenario_Two_Output_Rows_Are_Outcomes_Pruned_And_Report_Object_Retained: scenario two-output pass and report rows are shared outcomes, pruned, with the report object retained.

/// Scenario two-output pass and report rows are shared outcomes, pruned, with the report object retained.
#[test]
fn Scenario_Two_Output_Rows_Are_Outcomes_Pruned_And_Report_Object_Retained() {
	let _Serial = Serial::Fn();

	let Temp = Temp("scenario-two-output");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Overrides = bbtree::unsync::BBTreeMap::new();

	let Scenario = |ID: &str| {
		format!(
			"Schema = \"land.scenario-runner.scenario/1\"\nID = \"{ID}\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = {{ actual = '{{\"value\":1}}', assertions = '[{{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}}]' }}\n"
		)
	};

	Scratch::Write::Fn(
		Root,
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoA.toml",
		&Scenario("repo-scenario-a"),
	);

	Scratch::Write::Fn(
		Root,
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoB.toml",
		&Scenario("repo-scenario-b"),
	);

	for ID in ["repo-scenario-a", "repo-scenario-b"] {
		let Path = Root.join(format!(
			"Element/Maintain/Configuration/Source/Performance/Scenario/{}.toml",
			match ID {
				"repo-scenario-a" => "RepoA",

				_ => "RepoB",
			}
		));

		let Path_Str = Path.to_str().expect("scenario path");

		let Result = ::Scenario::Runner::Entry::Run::Fn(
			Root, Path_Str, false, &Overrides,
		)
		.expect("scenario run");

		assert_eq!(Result.Report.Verdict, ::Scenario::Report::Verdict::Pass);
	}

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Scenario_Markers: Vec<(String, Hosted::Stage::Cache::Marker)> = Manager
		.Entries()
		.into_iter()
		.filter_map(|Entry| {
			if Entry.Namespace != "maintain-test"
				|| !Entry.Name.starts_with("scenario:")
			{
				return None;
			}

			let Marker =
				serde_json::from_value::<Hosted::Stage::Cache::Marker>(
					Entry.Payload,
				)
				.ok()?;

			Some((Entry.Name, Marker))
		})
		.collect();

	assert_eq!(Scenario_Markers.len(), 2);

	for (Name, Marker) in &Scenario_Markers {
		assert_eq!(Marker.Outputs.len(), 2);

		assert_eq!(
			Marker.Outputs[0].At,
			Incremental::Pass_Output("Maintain.Test", Name).At
		);

		assert_eq!(Marker.Outputs[1].At, ::Scenario::Cache::Report_At(Name));

		assert!(
			Hosted::Stage::Cache::Read_Object(
				&Manager,
				&Marker.Outputs[1].Digest
			)
			.is_some()
		);
	}

	let Outcomes = Incremental::Outcomes(Root);

	assert!(Outcomes.iter().any(|Each| {
		Each.Stage == "Maintain.Test"
			&& Each.Name == "scenario:repo-scenario-a"
			&& Each.Passed
	}));

	assert!(Outcomes.iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && Each.Passed
	}));

	let Metrics = LibraryMaintain::Performance::Metrics::Build::Fn(
		&LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
			Stages: Hosted::Stage::Read(),

			Outcomes: Outcomes.clone(),

			..Default::default()
		},
	);

	let Verification = Metrics.Verification.as_ref().expect("verification row");

	assert_eq!(Verification.Outcomes_Scenario, 2);

	let _ = Hosted::Stage::Cache::Collect(&Manager, None);

	for (_, Marker) in &Scenario_Markers {
		assert!(
			Hosted::Stage::Cache::Read_Object(
				&Manager,
				&Marker.Outputs[1].Digest
			)
			.is_some()
		);
	}

	let Active_Prune = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Active_Prune.Failed, 0);

	let Active_Outcomes = Incremental::Outcomes(Root);

	assert!(
		Active_Outcomes
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-a")
	);

	assert!(
		Active_Outcomes
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	let A_Entry = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-a"
		})
		.expect("scenario A entry");

	let A_Key = A_Entry.Key().expect("scenario A key");

	let A_Lease = Manager.Lease(&A_Key).expect("scenario A lease");

	std::fs::remove_file(Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoA.toml",
	))
	.expect("remove repo scenario A");

	let Leased_Prune = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(Leased_Prune.Pruned >= 1);

	assert_eq!(Leased_Prune.Failed, 1);

	assert!(
		Leased_Prune.Namespaces.iter().any(|Each| {
			Each.Namespace == "maintain-test" && Each.Failed == 1
		})
	);

	let Leased_Outcomes = Incremental::Outcomes(Root);

	assert!(
		Leased_Outcomes
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-a")
	);

	assert!(
		Leased_Outcomes
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	let A_Marker = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
		Manager
			.Entries()
			.into_iter()
			.find(|Entry| {
				Entry.Namespace == "maintain-test"
					&& Entry.Name == "scenario:repo-scenario-a"
			})
			.expect("leased scenario A entry")
			.Payload,
	)
	.expect("leased scenario A marker");

	assert!(
		Hosted::Stage::Cache::Read_Object(
			&Manager,
			&A_Marker.Outputs[1].Digest
		)
		.is_some()
	);

	drop(A_Lease);

	let Removed_Prune = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(Removed_Prune.Pruned >= 1);

	assert_eq!(Removed_Prune.Failed, 0);

	let After_Remove = Incremental::Outcomes(Root);

	assert!(
		!After_Remove
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-a")
	);

	assert!(
		After_Remove.iter().any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	let Active_Entry = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-b"
		})
		.expect("active scenario entry");

	let Active_Marker = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
		Active_Entry.Payload,
	)
	.expect("active scenario marker");

	let Report_Path = Hosted::Stage::Cache::Object_Path(
		&Manager,
		&Active_Marker.Outputs[1].Digest,
	)
	.expect("scenario report object path");

	std::fs::remove_file(&Report_Path).expect("remove scenario report object");

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	let Healed = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(Healed.Corrupt >= 1);

	assert_eq!(Healed.Failed, 0);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	let Invalid_Bytes = b"not a scenario result payload";

	let Invalid_Digest = Hosted::Digest::Bytes::Fn(Invalid_Bytes);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Manager,
		&Invalid_Digest,
		Invalid_Bytes,
	));

	let Invalid_Identity = Incremental::Identity_From_Digests(
		"maintain-test",
		"Maintain.Test",
		"scenario:repo-scenario-b",
		"input-invalid",
		"owner-invalid",
		"gen-invalid",
		"config-invalid",
	)
	.expect("invalid scenario identity");

	let Invalid_Outputs = vec![
		Incremental::Pass_Output("Maintain.Test", "scenario:repo-scenario-b"),
		Hosted::Stage::Cache::Output {
			At: ::Scenario::Cache::Report_At("scenario:repo-scenario-b"),

			Digest: Invalid_Digest.clone(),
		},
	];

	let Invalid_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Test",
		&Invalid_Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&Invalid_Outputs),
		Invalid_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,
		Root,
		&Invalid_Identity,
		&Invalid_Marker,
	));

	let Invalid_Outcomes = Incremental::Outcomes(Root);

	assert!(Invalid_Outcomes.iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && !Each.Passed
	}));

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	let Invalid_Prune = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(Invalid_Prune.Corrupt >= 1);

	assert_eq!(Invalid_Prune.Failed, 0);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	let RepoB_Path = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoB.toml",
	);

	let RepoB_Str = RepoB_Path.to_str().expect("repo B path");

	let Healed_Run =
		::Scenario::Runner::Entry::Run::Fn(Root, RepoB_Str, false, &Overrides)
			.expect("healed scenario run");

	assert_eq!(Healed_Run.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Healed_Outcomes = Incremental::Outcomes(Root);

	assert!(Healed_Outcomes.iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && Each.Passed
	}));

	let Healed_Marker = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-b"
		})
		.expect("healed scenario marker");

	let Healed_Marker = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
		Healed_Marker.Payload,
	)
	.expect("healed scenario marker decode");

	assert_eq!(Healed_Marker.Outputs.len(), 2);

	assert!(
		Hosted::Stage::Cache::Read_Object(
			&Manager,
			&Healed_Marker.Outputs[1].Digest,
		)
		.is_some()
	);

	let Healed_Generator = Healed_Marker.Generator.clone();

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,
			"Maintain.Test",
			"scenario:repo-scenario-b",
			"stale-generator",
		),
		1
	);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	let Rehealed_Run =
		::Scenario::Runner::Entry::Run::Fn(Root, RepoB_Str, false, &Overrides)
			.expect("rehealed scenario run");

	assert_eq!(Rehealed_Run.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,
			"Maintain.Test",
			"scenario:repo-scenario-b",
			&Healed_Generator,
		),
		0
	);

	assert!(Incremental::Outcomes(Root).iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && Each.Passed
	}));

	let Rehealed_Marker = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-b"
		})
		.expect("rehealed marker entry");

	let Rehealed_Marker =
		serde_json::from_value::<Hosted::Stage::Cache::Marker>(
			Rehealed_Marker.Payload,
		)
		.expect("rehealed marker decode");

	let Original_Bytes = Hosted::Stage::Cache::Read_Object(
		&Manager,
		&Rehealed_Marker.Outputs[1].Digest,
	)
	.expect("rehealed report object");

	let mut Payload: serde_json::Value =
		serde_json::from_slice(&Original_Bytes)
			.expect("rehealed report payload");

	Payload["Report"]["verdict"] = serde_json::json!("FAIL");

	let Failed_Bytes =
		serde_json::to_vec(&Payload).expect("failed scenario report payload");

	let Failed_Digest = Hosted::Digest::Bytes::Fn(&Failed_Bytes);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Manager,
		&Failed_Digest,
		&Failed_Bytes,
	));

	let Failed_Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-test",
		"scenario:repo-scenario-b",
		&Rehealed_Marker.Generator,
	)
	.With_Input(&Rehealed_Marker.Input_Digest)
	.With_Configuration(&Rehealed_Marker.Configuration_Digest);

	let Failed_Outputs = vec![
		Incremental::Pass_Output("Maintain.Test", "scenario:repo-scenario-b"),
		Hosted::Stage::Cache::Output {
			At: ::Scenario::Cache::Report_At("scenario:repo-scenario-b"),

			Digest: Failed_Digest.clone(),
		},
	];

	let Failed_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Test",
		&Failed_Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&Failed_Outputs),
		Failed_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,
		Root,
		&Failed_Identity,
		&Failed_Marker,
	));

	let NonPass_Outcomes = Incremental::Outcomes(Root);

	assert!(NonPass_Outcomes.iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && !Each.Passed
	}));

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	let NonPass_Prune = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(NonPass_Prune.Corrupt >= 1);

	assert_eq!(NonPass_Prune.Failed, 0);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	let Final_Run =
		::Scenario::Runner::Entry::Run::Fn(Root, RepoB_Str, false, &Overrides)
			.expect("final healed scenario run");

	assert_eq!(Final_Run.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	assert!(Incremental::Outcomes(Root).iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && Each.Passed
	}));

	let Final_Marker_Entry = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-b"
		})
		.expect("final marker entry");

	let Final_Marker = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
		Final_Marker_Entry.Payload,
	)
	.expect("final marker decode");

	let Final_Bytes = Hosted::Stage::Cache::Read_Object(
		&Manager,
		&Final_Marker.Outputs[1].Digest,
	)
	.expect("final report object");

	let mut Final_Payload: serde_json::Value =
		serde_json::from_slice(&Final_Bytes).expect("final report payload");

	Final_Payload["Report"]["summary"]["failed"] = serde_json::json!(1);

	let Inconsistent_Bytes = serde_json::to_vec(&Final_Payload)
		.expect("inconsistent scenario payload");

	let Inconsistent_Digest = Hosted::Digest::Bytes::Fn(&Inconsistent_Bytes);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Manager,
		&Inconsistent_Digest,
		&Inconsistent_Bytes,
	));

	let Inconsistent_Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-test",
		"scenario:repo-scenario-b",
		&Final_Marker.Generator,
	)
	.With_Input(&Final_Marker.Input_Digest)
	.With_Configuration(&Final_Marker.Configuration_Digest);

	let Inconsistent_Outputs = vec![
		Incremental::Pass_Output("Maintain.Test", "scenario:repo-scenario-b"),
		Hosted::Stage::Cache::Output {
			At: ::Scenario::Cache::Report_At("scenario:repo-scenario-b"),

			Digest: Inconsistent_Digest.clone(),
		},
	];

	let Inconsistent_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Test",
		&Inconsistent_Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&Inconsistent_Outputs),
		Inconsistent_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,
		Root,
		&Inconsistent_Identity,
		&Inconsistent_Marker,
	));

	let Inconsistent_Outcomes = Incremental::Outcomes(Root);

	assert!(Inconsistent_Outcomes.iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && !Each.Passed
	}));

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	let Inconsistent_Prune = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(Inconsistent_Prune.Corrupt >= 1);

	assert_eq!(Inconsistent_Prune.Failed, 0);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	let Invalidate_Run =
		::Scenario::Runner::Entry::Run::Fn(Root, RepoB_Str, false, &Overrides)
			.expect("invalidate scenario run");

	assert_eq!(
		Invalidate_Run.Report.Verdict,
		::Scenario::Report::Verdict::Pass
	);

	assert_eq!(
		Incremental::Invalidate(
			Root,
			"Maintain.Test",
			"scenario:repo-scenario-b"
		),
		1
	);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	assert!(
		Hosted::Stage::Read()
			.iter()
			.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
	);

	let mut Sorted = Incremental::Verification_Namespaces.to_vec();

	Sorted.sort();

	Sorted.dedup();

	assert_eq!(Sorted.len(), Incremental::Verification_Namespaces.len());

	for Namespace in Incremental::Verification_Namespaces {
		assert!(
			Hosted::Cache::Key::Key::Of(
				*Namespace, "slot", "producer", "source"
			)
			.is_ok(),
			"namespace {Namespace}"
		);
	}

	assert_eq!(
		Incremental::Namespace_For_Stage("Maintain.Validate.Certificate"),
		"maintain-validate-certificate"
	);

	assert_eq!(
		Incremental::Namespace_For_Stage("Maintain.Documentation.Verify"),
		"maintain-documentation-verify"
	);

	assert_eq!(
		Incremental::Namespace_For_Stage("Maintain.Provenance.Shard"),
		"maintain-provenance-shard"
	);
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
