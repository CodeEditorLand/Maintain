//! # Test::VerifyCacheGc::Prune::Scenario_Manifest_And_Certificate_Manifest_Keep_Active_Prune_Retired: scenario and certificate manifests keep active rows while retired rows are pruned.

/// Scenario and certificate manifests keep active rows while retired rows are pruned.
#[test]
fn Scenario_Manifest_And_Certificate_Manifest_Keep_Active_Prune_Retired() {
	let _Serial = Serial::Fn();

	let Temp = Temp("manifests");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	assert!(Pass(
		Root,
		"Maintain.Test",
		"scenario:runner-selftest",
		"gen-selftest"
	));

	assert!(Pass(
		Root,
		"Maintain.Test",
		"scenario:retired-scenario",
		"gen-retired"
	));

	assert!(Pass(Root, "Maintain.Test", "scenario:custom-adhoc", "gen-adhoc"));

	assert!(Pass(Root, "Maintain.Test", "scenario:repo-scenario", "gen-repo"));

	Scratch::Write::Fn(
		Root,
		"Element/Common/Source/A.ts",
		"export const a = 1;\n",
	);

	assert!(Pass(
		Root,
		"Maintain.Test",
		"ts:Element/Common/Source/A.ts",
		"gen-ts"
	));

	Scratch::Write::Fn(
		Root,
		"Element/Maintain/Configuration/Source/Performance/Scenario/Repo.toml",
		"Schema = \"land.scenario-runner.scenario/1\"\nID = \"repo-scenario\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}]' }\n",
	);

	let Adhoc_Prune = LibraryMaintain::Test::Cache::Prune(
		Root,
		"Maintain.Test",
		None,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Adhoc_Prune.Failed, 0);

	assert!(
		Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "scenario:custom-adhoc")
	);

	let Maintained = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Maintained.Failed, 0);

	let Test_Names = Names(Root, "maintain-test");

	assert!(Test_Names.iter().any(|Each| Each == "scenario:runner-selftest"));

	assert!(Test_Names.iter().any(|Each| Each == "scenario:repo-scenario"));

	assert!(
		Test_Names.iter().any(|Each| Each == "ts:Element/Common/Source/A.ts")
	);

	assert!(!Test_Names.iter().any(|Each| Each == "scenario:retired-scenario"));

	assert!(!Test_Names.iter().any(|Each| Each == "scenario:custom-adhoc"));

	std::fs::remove_file(Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/Repo.toml",
	))
	.expect("remove repo scenario");

	let After_Removal = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(After_Removal.Pruned >= 1);

	assert!(
		!Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "scenario:repo-scenario")
	);

	let Active_Certificates =
		LibraryMaintain::Validate::Certificate::Active_Paths();

	assert!(!Active_Certificates.is_empty());

	assert!(Active_Certificates.windows(2).all(|Each| Each[0] < Each[1]));

	let Active_Certificate = Active_Certificates[0].clone();

	assert!(Pass(
		Root,
		"Maintain.Validate.Certificate",
		&Active_Certificate,
		"gen-active-cert",
	));

	assert!(Pass(
		Root,
		"Maintain.Validate.Certificate",
		"Removed/Certificate.json",
		"gen-removed-cert",
	));

	assert!(!LibraryMaintain::Validate::Certificate::Removed(
		&Active_Certificate,
		&Active_Certificates,
	));

	assert!(LibraryMaintain::Validate::Certificate::Removed(
		"Removed/Certificate.json",
		&Active_Certificates,
	));

	let Certificate_Prune =
		LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
			Root,
			Incremental::Gate_Owned_Namespaces,
			LibraryMaintain::Test::Cache::Maximum_Entries,
		);

	assert_eq!(Certificate_Prune.Failed, 0);

	let Certificate_Names = Names(Root, "maintain-validate-certificate");

	assert!(Certificate_Names.iter().any(|Each| Each == &Active_Certificate));

	assert!(
		!Certificate_Names
			.iter()
			.any(|Each| Each == "Removed/Certificate.json")
	);
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Names::Fn as Names;
use crate::Support::Pass::Fn as Pass;
use crate::Support::Temp::Fn as Temp;
