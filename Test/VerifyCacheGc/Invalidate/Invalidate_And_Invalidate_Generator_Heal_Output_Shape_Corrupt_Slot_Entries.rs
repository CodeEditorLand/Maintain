//! # Test::VerifyCacheGc::Invalidate::Invalidate_And_Invalidate_Generator_Heal_Output_Shape_Corrupt_Slot_Entries: Invalidate and Invalidate_Generator heal output-shape corrupt slot entries.

/// Invalidate and Invalidate_Generator heal output-shape corrupt slot entries.
#[test]
fn Invalidate_And_Invalidate_Generator_Heal_Output_Shape_Corrupt_Slot_Entries()
{
	let _Serial = Serial::Fn();

	let Temp = Temp("invalidate-output-shape-corrupt");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Write_Marker =
		|Name: &str, Producer: &str, Marker: &Hosted::Stage::Cache::Marker| {
			let Key = Hosted::Cache::Key::Key::Of(
				"maintain-validate",
				Name,
				Producer,
				"source-shape",
			)
			.expect("shape key");

			let Value =
				serde_json::to_value(Marker).expect("shape marker value");

			assert!(Manager.Write(&Key, &Value).is_ok());
		};

	let Digest_Identity = Identity(
		"maintain-validate",
		Incremental::Stage_Validate,
		"Digest_Corrupt",
		"gen-shape",
	);

	let Digest_Outputs = vec![Incremental::Pass_Output(
		Incremental::Stage_Validate,
		"Digest_Corrupt",
	)];

	let mut Digest_Marker = Hosted::Stage::Cache::Marker::New(
		Incremental::Stage_Validate,
		&Digest_Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&Digest_Outputs),
		Digest_Outputs,
	);

	Digest_Marker.Output_Digest = String::from("tampered-output-digest");

	Write_Marker("Digest_Corrupt", "producer-digest", &Digest_Marker);

	assert_eq!(
		Incremental::Invalidate(
			Root,
			Incremental::Stage_Validate,
			"Digest_Corrupt"
		),
		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 1);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Digest_Corrupt")
	);

	let Empty_Identity = Identity(
		"maintain-validate",
		Incremental::Stage_Validate,
		"Empty_Outputs",
		"gen-shape",
	);

	let Empty_Marker = Hosted::Stage::Cache::Marker::New(
		Incremental::Stage_Validate,
		&Empty_Identity,
		"",
		Vec::new(),
	);

	Write_Marker("Empty_Outputs", "producer-empty", &Empty_Marker);

	assert_eq!(
		Incremental::Invalidate(
			Root,
			Incremental::Stage_Validate,
			"Empty_Outputs"
		),
		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 2);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Empty_Outputs")
	);

	let Generator_Digest_Identity = Identity(
		"maintain-validate",
		Incremental::Stage_Validate,
		"Generator_Digest_Corrupt",
		"gen-shape-match",
	);

	let Generator_Outputs = vec![Incremental::Pass_Output(
		Incremental::Stage_Validate,
		"Generator_Digest_Corrupt",
	)];

	let mut Generator_Marker = Hosted::Stage::Cache::Marker::New(
		Incremental::Stage_Validate,
		&Generator_Digest_Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&Generator_Outputs),
		Generator_Outputs,
	);

	Generator_Marker.Output_Digest =
		String::from("tampered-generator-output-digest");

	Write_Marker(
		"Generator_Digest_Corrupt",
		"producer-generator-digest",
		&Generator_Marker,
	);

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,
			Incremental::Stage_Validate,
			"Generator_Digest_Corrupt",
			"gen-shape-match",
		),
		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 3);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Generator_Digest_Corrupt")
	);

	let Generator_Empty_Identity = Identity(
		"maintain-validate",
		Incremental::Stage_Validate,
		"Generator_Empty",
		"gen-shape-empty",
	);

	let Generator_Empty = Hosted::Stage::Cache::Marker::New(
		Incremental::Stage_Validate,
		&Generator_Empty_Identity,
		"",
		Vec::new(),
	);

	Write_Marker(
		"Generator_Empty",
		"producer-generator-empty",
		&Generator_Empty,
	);

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,
			Incremental::Stage_Validate,
			"Generator_Empty",
			"gen-shape-empty",
		),
		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 4);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Generator_Empty")
	);

	let Foreign_Stage_Identity = Identity(
		"maintain-validate",
		Incremental::Stage_Validate,
		"Foreign_Stage_Corrupt",
		"gen-foreign-stage",
	);

	let Foreign_Stage_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Other",
		&Foreign_Stage_Identity,
		"",
		Vec::new(),
	);

	Write_Marker(
		"Foreign_Stage_Corrupt",
		"producer-foreign-stage",
		&Foreign_Stage_Marker,
	);

	assert_eq!(
		Incremental::Invalidate(
			Root,
			Incremental::Stage_Validate,
			"Foreign_Stage_Corrupt"
		),
		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 5);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Foreign_Stage_Corrupt")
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
		Incremental::Invalidate_Generator(
			Root,
			Incremental::Stage_Gate,
			"gate",
			"gen-other"
		),
		0
	);

	assert_eq!(Incremental::Last_Invalidated(), 5);

	assert!(Has_Gate_Section(Root));

	let Pruned = Incremental::Prune(Root, "", None, 64);

	assert_eq!(Pruned.Invalidated, 5);

	assert_eq!(Incremental::Last_Invalidated(), 0);
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Serial};

use crate::Support::Has_Gate_Section::Fn as Has_Gate_Section;
use crate::Support::Identity::Fn as Identity;
use crate::Support::Names::Fn as Names;
use crate::Support::Temp::Fn as Temp;
