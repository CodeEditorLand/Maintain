//! # Test::VerifyCacheGc::Scenario::Scenario_Leased_Two_Output_Row_Is_Retained_Then_Pruned_With_Object_Swept: a leased two-output scenario row is retained then pruned with its object swept.

/// A leased two-output scenario row is retained then pruned with its object swept.
#[test]
fn Scenario_Leased_Two_Output_Row_Is_Retained_Then_Pruned_With_Object_Swept() {
	let _Serial = Serial::Fn();

	let Temp = Temp("scenario-leased-two-output");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Overrides = bbtree::unsync::BBTreeMap::new();

	let Scenario_Text = "Schema = \"land.scenario-runner.scenario/1\"\nID = \"repo-scenario-leased\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}]' }\n";

	Scratch::Write::Fn(
		Root,
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoLeased.toml",
		Scenario_Text,
	);

	let Path = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoLeased.toml",
	);

	let Path_Str = Path.to_str().expect("scenario path");

	let Run =
		::Scenario::Runner::Entry::Run::Fn(Root, Path_Str, false, &Overrides)
			.expect("scenario run");

	assert_eq!(Run.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Entry = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-leased"
		})
		.expect("scenario marker entry");

	let Key = Entry.Key().expect("scenario marker key");

	let Marker =
		serde_json::from_value::<Hosted::Stage::Cache::Marker>(Entry.Payload)
			.expect("scenario marker decode");

	let Report_Digest = Marker.Outputs[1].Digest.clone();

	assert!(
		Hosted::Stage::Cache::Read_Object(&Manager, &Report_Digest).is_some()
	);

	let Lease = Manager.Lease(&Key).expect("scenario slot lease");

	let Keep: Vec<String> = Vec::new();

	let Leased_Prune =
		Incremental::Prune(Root, "Maintain.Test", Some(&Keep), 64);

	assert_eq!(Leased_Prune.Scanned, 1);

	assert_eq!(Leased_Prune.Pruned, 1);

	assert_eq!(Leased_Prune.Corrupt, 0);

	assert_eq!(Leased_Prune.Failed, 1);

	assert!(
		Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "scenario:repo-scenario-leased")
	);

	assert!(
		Hosted::Stage::Cache::Read_Object(&Manager, &Report_Digest).is_some()
	);

	assert!(Incremental::Outcomes(Root).iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-leased" && Each.Passed
	}));

	drop(Lease);

	let After = Incremental::Prune(Root, "Maintain.Test", Some(&Keep), 64);

	assert_eq!(After.Scanned, 1);

	assert_eq!(After.Pruned, 1);

	assert_eq!(After.Failed, 0);

	assert!(
		!Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "scenario:repo-scenario-leased")
	);

	assert!(
		Hosted::Stage::Cache::Read_Object(&Manager, &Report_Digest).is_none()
	);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-leased")
	);
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Names::Fn as Names;
use crate::Support::Temp::Fn as Temp;
