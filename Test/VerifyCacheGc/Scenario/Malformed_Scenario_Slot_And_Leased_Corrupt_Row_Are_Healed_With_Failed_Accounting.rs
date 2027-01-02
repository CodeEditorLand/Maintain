//! # Test::VerifyCacheGc::Scenario::Malformed_Scenario_Slot_And_Leased_Corrupt_Row_Are_Healed_With_Failed_Accounting: malformed scenario slots and leased corrupt rows are healed with failed accounting.

/// Malformed scenario slots and leased corrupt rows are healed with failed accounting.
#[test]
fn Malformed_Scenario_Slot_And_Leased_Corrupt_Row_Are_Healed_With_Failed_Accounting()
 {
	let _Serial = Serial::Fn();

	let Temp = Temp("malformed-scenario-leased-corrupt");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Identity = Incremental::Identity_From_Digests(
		"maintain-test",
		"Maintain.Test",
		"scenario:tampered",
		"input-tampered",
		"owner-tampered",
		"gen-tampered",
		"config-tampered",
	)
	.expect("tampered scenario identity");

	let Outputs = vec![
		Incremental::Pass_Output("Maintain.Test", "scenario:tampered"),
		Hosted::Stage::Cache::Output {
			At: String::from("derivation:WrongScenarioReport#Output"),

			Digest: Hosted::Digest::Bytes::Fn(b"wrong scenario report"),
		},
	];

	let Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Test",
		&Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&Outputs),
		Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(&Manager, Root, &Identity, &Marker));

	assert_eq!(
		Incremental::Invalidate(Root, "Maintain.Test", "scenario:tampered"),
		1
	);

	assert!(
		!Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "scenario:tampered")
	);

	assert!(Hosted::Stage::Cache::Record(&Manager, Root, &Identity, &Marker));

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,
			"Maintain.Test",
			"scenario:tampered",
			"different-generator",
		),
		1
	);

	assert!(
		!Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "scenario:tampered")
	);

	assert!(Hosted::Stage::Cache::Record(&Manager, Root, &Identity, &Marker));

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:tampered")
	);

	let Tampered_Entry = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:tampered"
		})
		.expect("tampered scenario entry");

	let Tampered_Key = Tampered_Entry.Key().expect("tampered scenario key");

	let Tampered_Lease =
		Manager.Lease(&Tampered_Key).expect("tampered scenario lease");

	let Tampered_Keep = vec![String::from("scenario:tampered")];

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	let Leased_Malformed =
		Incremental::Prune(Root, "Maintain.Test", Some(&Tampered_Keep), 64);

	assert_eq!(Leased_Malformed.Scanned, 1);

	assert_eq!(Leased_Malformed.Corrupt, 1);

	assert_eq!(Leased_Malformed.Pruned, 0);

	assert_eq!(Leased_Malformed.Failed, 1);

	assert!(Leased_Malformed.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Corrupt == 1
			&& Each.Failed == 1
	}));

	assert!(
		Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "scenario:tampered")
	);

	drop(Tampered_Lease);

	let Healed_Malformed =
		Incremental::Prune(Root, "Maintain.Test", Some(&Tampered_Keep), 64);

	assert_eq!(Healed_Malformed.Scanned, 1);

	assert_eq!(Healed_Malformed.Corrupt, 1);

	assert_eq!(Healed_Malformed.Pruned, 0);

	assert_eq!(Healed_Malformed.Failed, 0);

	assert!(
		!Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "scenario:tampered")
	);

	assert!(
		Hosted::Stage::Read()
			.iter()
			.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
	);

	let Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-validate",
		"Corrupt_Leased",
		"producer-corrupt",
		"source-corrupt",
	)
	.expect("corrupt leased key");

	assert!(
		Manager
			.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	let Lease = Manager.Lease(&Corrupt_Key).expect("corrupt lease");

	Incremental::Reset_Prune_State();

	let Leased =
		Incremental::Prune(Root, Incremental::Stage_Validate, None, 64);

	assert_eq!(Leased.Scanned, 1);

	assert_eq!(Leased.Corrupt, 1);

	assert_eq!(Leased.Failed, 1);

	assert!(Leased.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-validate"
			&& Each.Corrupt == 1
			&& Each.Failed == 1
	}));

	assert!(
		Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Corrupt_Leased")
	);

	drop(Lease);

	let Retry = Incremental::Prune(Root, Incremental::Stage_Validate, None, 64);

	assert_eq!(Retry.Scanned, 1);

	assert_eq!(Retry.Corrupt, 1);

	assert_eq!(Retry.Failed, 0);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Corrupt_Leased")
	);
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Serial};

use crate::Support::Names::Fn as Names;
use crate::Support::Temp::Fn as Temp;
