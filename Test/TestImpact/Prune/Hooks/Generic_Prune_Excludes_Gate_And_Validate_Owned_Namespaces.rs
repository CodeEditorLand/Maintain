//! # Test::TestImpact::Prune::Hooks::Generic_Prune_Excludes_Gate_And_Validate_Owned_Namespaces: Generic prune excludes Gate and Validate owned namespaces.

/// Generic prune excludes Gate and Validate owned namespaces.
#[test]
fn Generic_Prune_Excludes_Gate_And_Validate_Owned_Namespaces() {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("generic-prune-exclusion");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

	let Record = |Stage: &str, Name: &str| -> bool {
		let Namespace = Incremental::Namespace_For_Stage(Stage);

		let Identity = Incremental::Identity_From_Digests(
			&Namespace, Stage, Name, "input", "owner", "gen", "config",
		)
		.expect("identity");

		Incremental::Record(Root, &Identity, Stage, Name)
	};

	assert!(Record("Maintain.Gate", "Gate_Check"));

	assert!(Record("Maintain.TypeScriptValidity", "TS_Project"));

	assert!(Record("Maintain.Validate", "Validator_A"));

	assert!(Record("Maintain.Validate.Certificate", "Certificate_A"));

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",
		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,
		"Element/Common/Source/A.ts",
		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	for Owned in Incremental::Validate_Owned_Namespaces {
		assert!(Incremental::Generic_Prune_Excluded_Namespaces.contains(Owned));
	}

	let Report = LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
		Root,
		Incremental::Generic_Prune_Excluded_Namespaces,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Report.Failed, 0);

	assert!(
		Report.Namespaces.iter().any(|Each| Each.Namespace == "maintain-test")
	);

	assert!(Report.Namespaces.iter().all(|Each| {
		!Incremental::Generic_Prune_Excluded_Namespaces
			.contains(&Each.Namespace.as_str())
	}));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	for (Namespace, Name) in [
		("maintain-gate", "Gate_Check"),
		("maintain-typescript-validity", "TS_Project"),
		("maintain-validate", "Validator_A"),
		("maintain-validate-certificate", "Certificate_A"),
	] {
		assert!(
			Manager
				.Entries()
				.iter()
				.any(|Each| Each.Namespace == Namespace && Each.Name == Name)
		);
	}

	let Generic_Snapshot =
		Incremental::Last_Prune().expect("generic prune snapshot");

	LibraryMaintain::Gate::Incremental::Prune_Owned(Root);

	let Gate_Report = Incremental::Last_Prune().expect("gate prune snapshot");

	assert_ne!(Gate_Report, Generic_Snapshot);

	assert!(Gate_Report.Namespaces.iter().all(|Each| {
		Incremental::Gate_Owned_Namespaces.contains(&Each.Namespace.as_str())
	}));

	assert!(
		Gate_Report.Namespaces.iter().any(|Each| {
			Each.Namespace == "maintain-gate" && Each.Pruned >= 1
		})
	);

	assert!(Gate_Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-typescript-validity" && Each.Kept >= 1
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-gate" && Each.Name == "Gate_Check"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-typescript-validity"
			&& Each.Name == "TS_Project"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate-certificate"
			&& Each.Name == "Certificate_A"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == Suite.Name
	}));

	let Before_Bypass = Incremental::Last_Prune();

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		LibraryMaintain::Gate::Incremental::Prune_Owned(Root);
	}

	assert_eq!(Incremental::Last_Prune(), Before_Bypass);

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact::{self, Suite};
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
