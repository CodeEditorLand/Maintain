//! # Test::VerifyCacheGc::Invalidate::Invalidate_Slot_Heals_Corrupt_And_Foreign_Schema_Entries_And_Keeps_Gate_Section: Invalidate heals corrupt and foreign-schema slot entries and keeps the gate section.

/// Invalidate heals corrupt and foreign-schema slot entries and keeps the gate section.
#[test]
fn Invalidate_Slot_Heals_Corrupt_And_Foreign_Schema_Entries_And_Keeps_Gate_Section()
 {
	let _Serial = Serial::Fn();

	let Temp = Temp("invalidate-slot-corrupt");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-validate",
		"Corrupt_Slot",
		"producer-corrupt",
		"source-corrupt",
	)
	.expect("corrupt slot key");

	assert!(
		Manager
			.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	assert_eq!(
		Incremental::Invalidate(
			Root,
			Incremental::Stage_Validate,
			"Corrupt_Slot"
		),
		1
	);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Corrupt_Slot")
	);

	let Foreign_Identity = Identity(
		"maintain-validate",
		Incremental::Stage_Validate,
		"Foreign_Slot",
		"gen-foreign",
	);

	let Foreign_Outputs = vec![Incremental::Pass_Output(
		Incremental::Stage_Validate,
		"Foreign_Slot",
	)];

	let Foreign_Marker = Hosted::Stage::Cache::Marker::New(
		Incremental::Stage_Validate,
		&Foreign_Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&Foreign_Outputs),
		Foreign_Outputs,
	);

	let mut Foreign_Value = serde_json::to_value(&Foreign_Marker)
		.expect("foreign slot marker value");

	Foreign_Value["Schema"] = serde_json::json!("land.foreign-schema/1");

	let Foreign_Key = Hosted::Cache::Key::Key::Of(
		"maintain-validate",
		"Foreign_Slot",
		"producer-foreign",
		"source-foreign",
	)
	.expect("foreign slot key");

	assert!(Manager.Write(&Foreign_Key, &Foreign_Value).is_ok());

	assert_eq!(
		Incremental::Invalidate(
			Root,
			Incremental::Stage_Validate,
			"Foreign_Slot"
		),
		1
	);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Foreign_Slot")
	);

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

	assert_eq!(
		Incremental::Invalidate(Root, Incremental::Stage_Gate, "gate"),
		0
	);

	assert!(Has_Gate_Section(Root));
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Serial};

use crate::Support::Has_Gate_Section::Fn as Has_Gate_Section;
use crate::Support::Identity::Fn as Identity;
use crate::Support::Names::Fn as Names;
use crate::Support::Temp::Fn as Temp;
