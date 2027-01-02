//! # Test::VerifyCacheGc::Marker::Invalid_Identity_Verification_Marker_Is_Corrupt_And_Evicted: an invalid-identity verification marker is corrupt and evicted.

/// An invalid-identity verification marker is corrupt and evicted.
#[test]
fn Invalid_Identity_Verification_Marker_Is_Corrupt_And_Evicted() {
	let _Serial = Serial::Fn();

	let Temp = Temp("invalid-identity-marker");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Bad_Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-validate",
		"Invalid_Identity",
		"gen-invalid",
	);

	let Outputs =
		vec![Incremental::Pass_Output("Maintain.Validate", "Invalid_Identity")];

	let Bad_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Validate",
		&Bad_Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&Outputs),
		Outputs,
	);

	let Bad_Key = Hosted::Cache::Key::Key::Of(
		"maintain-validate",
		"Invalid_Identity",
		"producer-invalid",
		"source-invalid",
	)
	.expect("invalid identity key");

	assert!(Manager.Write(&Bad_Key, &Bad_Marker).is_ok());

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "Invalid_Identity")
	);

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,
			Incremental::Stage_Validate,
			"Invalid_Identity",
			"gen-invalid",
		),
		1
	);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Invalid_Identity")
	);

	assert!(Manager.Write(&Bad_Key, &Bad_Marker).is_ok());

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "Invalid_Identity")
	);

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	let Report =
		Incremental::Prune(Root, Incremental::Stage_Validate, None, 64);

	assert_eq!(Report.Scanned, 1);

	assert_eq!(Report.Corrupt, 1);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Failed, 0);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Invalid_Identity")
	);

	assert!(
		Hosted::Stage::Read()
			.iter()
			.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
	);
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Serial};

use crate::Support::Names::Fn as Names;
use crate::Support::Temp::Fn as Temp;
