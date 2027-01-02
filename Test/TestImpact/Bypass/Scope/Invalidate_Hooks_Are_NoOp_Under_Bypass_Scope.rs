//! # Test::TestImpact::Bypass::Scope::Invalidate_Hooks_Are_NoOp_Under_Bypass_Scope: Invalidate hooks are no-ops under bypass scope.

/// Invalidate hooks are no-ops under bypass scope.
#[test]
fn Invalidate_Hooks_Are_NoOp_Under_Bypass_Scope() {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("invalidate-bypass-scope");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Record = |Stage: &str, Name: &str| -> bool {
		let Namespace = Incremental::Namespace_For_Stage(Stage);

		let Identity = Incremental::Identity_From_Digests(
			&Namespace, Stage, Name, "input", "owner", "gen", "config",
		)
		.expect("identity");

		Incremental::Record(Root, &Identity, Stage, Name)
	};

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

	assert!(Record("Maintain.Validate", "Validator_A"));

	let Seeded = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Incremental::Last_Prune().expect("seeded prune"), Seeded);

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		assert_eq!(Incremental::Invalidate_Stage(Root, "Maintain.Test"), 0);

		assert_eq!(
			Incremental::Invalidate(Root, "Maintain.Test", &Suite.Name),
			0
		);

		assert_eq!(
			Incremental::Invalidate_Generator(
				Root,
				"Maintain.Test",
				&Suite.Name,
				"other-generator",
			),
			0
		);

		assert_eq!(
			Incremental::Invalidate_Cross_Owner(
				Root,
				&[String::from(
					"Element/Maintain/Configuration/Source/Registry.rs",
				)],
			),
			0
		);
	}

	assert!(Incremental::Last_Prune().is_none());

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == Suite.Name
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	assert!(
		Incremental::Invalidate_Generator(
			Root,
			"Maintain.Test",
			&Suite.Name,
			"other-generator",
		) >= 1
	);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == Suite.Name
	}));

	assert!(Incremental::Last_Invalidated() >= 1);

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Incremental::Invalidate(Root, "Maintain.Test", &Suite.Name) >= 1);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == Suite.Name
	}));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Incremental::Invalidate_Stage(Root, "Maintain.Test") >= 1);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == Suite.Name
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(
		Incremental::Invalidate_Cross_Owner(
			Root,
			&[String::from(
				"Element/Maintain/Configuration/Source/Registry.rs",
			)],
		) >= 1
	);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == Suite.Name
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact::{self, Suite};
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
