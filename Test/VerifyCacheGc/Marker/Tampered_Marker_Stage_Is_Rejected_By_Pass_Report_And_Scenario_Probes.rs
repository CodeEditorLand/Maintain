//! # Test::VerifyCacheGc::Marker::Tampered_Marker_Stage_Is_Rejected_By_Pass_Report_And_Scenario_Probes: a tampered marker stage is rejected by pass, report and scenario probes.

/// A tampered marker stage is rejected by pass, report and scenario probes.
#[test]
fn Tampered_Marker_Stage_Is_Rejected_By_Pass_Report_And_Scenario_Probes() {
	let _Serial = Serial::Fn();

	let Temp = Temp("tampered-marker-stage");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Tamper_Stage = |Namespace: &str, Name: &str, Stage: &str| {
		let Entry = Manager
			.Entries()
			.into_iter()
			.find(|Entry| Entry.Namespace == Namespace && Entry.Name == Name)
			.expect("tamper marker entry");

		let Key = Entry.Key().expect("tamper marker key");

		let mut Marker =
			serde_json::from_value::<Hosted::Stage::Cache::Marker>(
				Entry.Payload,
			)
			.expect("tamper marker decode");

		Marker.Stage = Stage.to_string();

		assert!(
			Manager
				.Write(
					&Key,
					&serde_json::to_value(&Marker)
						.expect("tamper marker value")
				)
				.is_ok()
		);
	};

	let Pass_Identity = Identity(
		&Incremental::Namespace_For_Stage(Incremental::Stage_Validate),
		Incremental::Stage_Validate,
		"Stage_Tamper",
		"gen-stage",
	);

	assert!(Pass(
		Root,
		Incremental::Stage_Validate,
		"Stage_Tamper",
		"gen-stage"
	));

	assert!(
		Incremental::Probe(
			Root,
			&Pass_Identity,
			Incremental::Stage_Validate,
			"Stage_Tamper",
		)
		.Is_Hit()
	);

	Tamper_Stage("maintain-validate", "Stage_Tamper", "Maintain.Other");

	assert!(
		!Incremental::Probe(
			Root,
			&Pass_Identity,
			Incremental::Stage_Validate,
			"Stage_Tamper",
		)
		.Is_Hit()
	);

	let Report_Identity = Identity(
		&Incremental::Namespace_For_Stage(Incremental::Stage_Validate),
		Incremental::Stage_Validate,
		"Report_Stage_Tamper",
		"gen-report-stage",
	);

	let mut Report =
		::ValidateModel::Report::Report::New("Report_Stage_Tamper");

	Report.Pass("check", "ok");

	assert!(Incremental::Record_Report(
		Root,
		&Report_Identity,
		Incremental::Stage_Validate,
		"Report_Stage_Tamper",
		&Report,
	));

	assert!(
		Incremental::Probe_Report(
			Root,
			&Report_Identity,
			Incremental::Stage_Validate,
			"Report_Stage_Tamper",
		)
		.Is_Hit()
	);

	Tamper_Stage("maintain-validate", "Report_Stage_Tamper", "Maintain.Other");

	assert!(
		!Incremental::Probe_Report(
			Root,
			&Report_Identity,
			Incremental::Stage_Validate,
			"Report_Stage_Tamper",
		)
		.Is_Hit()
	);

	let Overrides = bbtree::unsync::BBTreeMap::new();

	let Scenario_Text = "Schema = \"land.scenario-runner.scenario/1\"\nID = \"repo-scenario-stage\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}]' }\n";

	Scratch::Write::Fn(
		Root,
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoStage.toml",
		Scenario_Text,
	);

	let Path = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoStage.toml",
	);

	let Path_Str = Path.to_str().expect("scenario path");

	let Run =
		::Scenario::Runner::Entry::Run::Fn(Root, Path_Str, false, &Overrides)
			.expect("scenario run");

	assert_eq!(Run.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Definition =
		::Scenario::Schema::Parse(Scenario_Text).expect("scenario definition");

	let Before = ::Scenario::Cache::Run_Outcome_With(
		Root,
		&Definition,
		false,
		&Overrides,
		false,
		|| Err(String::from("must not run before tamper")),
	);

	assert!(Before.Result.is_ok());

	assert!(matches!(Before.Cache, Hosted::Stage::Cache_Status::Hit));

	Tamper_Stage(
		"maintain-test",
		"scenario:repo-scenario-stage",
		"Maintain.Other",
	);

	let Tampered = ::Scenario::Cache::Run_Outcome_With(
		Root,
		&Definition,
		false,
		&Overrides,
		false,
		|| Err(String::from("must run after tampered stage")),
	);

	assert!(Tampered.Result.is_err());

	assert!(matches!(Tampered.Cache, Hosted::Stage::Cache_Status::Miss));
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Identity::Fn as Identity;
use crate::Support::Pass::Fn as Pass;
use crate::Support::Temp::Fn as Temp;
