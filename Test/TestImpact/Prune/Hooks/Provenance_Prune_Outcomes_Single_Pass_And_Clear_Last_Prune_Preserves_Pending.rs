//! # Test::TestImpact::Prune::Hooks::Provenance_Prune_Outcomes_Single_Pass_And_Clear_Last_Prune_Preserves_Pending: Provenance prune outcomes single pass and clear last prune preserves pending.

/// Provenance prune outcomes single pass and clear last prune preserves pending.
#[test]
fn Provenance_Prune_Outcomes_Single_Pass_And_Clear_Last_Prune_Preserves_Pending()
 {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("provenance-prune");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

	let Active_Shard = LibraryMaintain::Provenance::Shard::Active_Names()
		.into_iter()
		.next()
		.expect("active shard name");

	let Record = |Stage: &str, Namespace: &str, Name: &str| -> bool {
		let Identity = Incremental::Identity_From_Digests(
			Namespace, Stage, Name, "input", "owner", "gen", "config",
		)
		.expect("provenance identity");

		Incremental::Record(Root, &Identity, Stage, Name)
	};

	let Shard_Stage = "Maintain.Provenance.Shard";

	let Shard_Namespace = Incremental::Namespace_For_Stage(Shard_Stage);

	assert!(Record(Shard_Stage, &Shard_Namespace, &Active_Shard));

	assert!(Record(Shard_Stage, &Shard_Namespace, "retired-shard"));

	let Check_Stage = "Maintain.Provenance.Check";

	let Check_Namespace = Incremental::Namespace_For_Stage(Check_Stage);

	assert!(Record(Check_Stage, &Check_Namespace, "check"));

	assert!(Record(Check_Stage, &Check_Namespace, "retired-check"));

	let Certificate_Stage = "Maintain.Provenance.Certificate";

	let Certificate_Namespace =
		Incremental::Namespace_For_Stage(Certificate_Stage);

	let Certificates: Vec<String> = LibraryMaintain::Registry::Ledger::Fn()
		.Generators
		.iter()
		.filter(|Each| !Each.Certificate.is_empty())
		.map(|Each| Each.ID.clone())
		.collect();

	if let Some(Active_Certificate) = Certificates.first() {
		assert!(Record(
			Certificate_Stage,
			&Certificate_Namespace,
			Active_Certificate,
		));
	}

	assert!(Record(
		Certificate_Stage,
		&Certificate_Namespace,
		"retired-certificate",
	));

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

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-provenance-check",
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

	let Report = LibraryMaintain::Provenance::Run::Prune_Outcomes(Root);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Report.Corrupt, 1);

	assert!(
		Report.Pruned
			>= match Certificates.is_empty() {
				true => 2,

				false => 3,
			}
	);

	assert!(Report.Namespaces.iter().all(|Each| {
		Each.Namespace == "maintain-provenance-shard"
			|| Each.Namespace == "maintain-provenance-check"
			|| Each.Namespace == "maintain-provenance-certificate"
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard"
			&& Each.Kept >= 1
			&& Each.Pruned >= 1
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-provenance-check"
			&& Each.Kept >= 1
			&& Each.Corrupt == 1
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-provenance-certificate" && Each.Kept >= 1
	}));

	if Certificates.is_empty() {
		assert!(Manager.Entries().iter().any(|Each| {
			Each.Namespace == "maintain-provenance-certificate"
				&& Each.Name == "retired-certificate"
		}));
	} else {
		assert!(Report.Namespaces.iter().any(|Each| {
			Each.Namespace == "maintain-provenance-certificate"
				&& Each.Pruned >= 1
				&& Each.Kept >= 1
		}));

		assert!(!Manager.Entries().iter().any(|Each| {
			Each.Namespace == "maintain-provenance-certificate"
				&& Each.Name == "retired-certificate"
		}));

		assert!(Manager.Entries().iter().any(|Each| {
			Each.Namespace == "maintain-provenance-certificate"
				&& Each.Name == Certificates[0]
		}));
	}

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),
		1
	);

	assert!(Impact::Cached(Root, &Suite, false));

	assert_eq!(
		Manager
			.Entries()
			.iter()
			.filter(|Each| Each.Namespace == "maintain-test")
			.count(),
		1
	);

	assert_eq!(Incremental::Last_Prune().expect("last prune snapshot"), Report);

	Incremental::Reset_Prune_State();

	assert!(Impact::Record(Root, &Suite, false));

	assert!(
		Incremental::Invalidate_Cross_Owner(
			Root,
			&[String::from(
				"Element/Maintain/Configuration/Source/Registry.rs"
			)],
		) >= 1
	);

	Incremental::Clear_Last_Prune();

	assert!(Incremental::Last_Prune().is_none());

	assert!(Incremental::Last_Invalidated() >= 1);

	let Consumed = Incremental::Prune_Except(
		Root,
		Incremental::Gate_Owned_Namespaces,
		None,
		Incremental::Maximum_Entries,
	);

	assert!(Consumed.Invalidated >= 1);

	assert_eq!(
		Incremental::Last_Prune().expect("prune snapshot after clear"),
		Consumed
	);

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact::{self, Suite};
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
