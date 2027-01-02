//! # Derivation::Catalog::Test::ZeroArtifactOutputDriftWithSameKeyMissesAndHeals: ZeroArtifactOutputDriftWithSameKeyMissesAndHeals
//!
//! ## Contract
//!
//! - Test body and negative controls preserved verbatim from the former inline `Catalog::Test` module; the test is named `Fn` per the nameless leaf convention.
//!
//! ## Limits
//!
//! - Test-only; writes only under the OS temp directory and removes it.

#[test]
fn Fn() {
	let _Serial =
		STAGE_LOCK.lock().unwrap_or_else(|Each| Each.into_inner());

	CAPTURED.lock().unwrap_or_else(|Each| Each.into_inner()).clear();

	let _Capture = Capture_Guard::Install();

	let Temp = Temp::Create("zero-drift");

	let Root = &Temp.Root;

	let File = Root.join("drift.txt");

	std::fs::write(&File, b"alpha").expect("write drift source");

	let Input = DriftInput { File: File.clone() };

	let First =
		super::super::Emit_Domain::Fn::<DriftDomain>(Root, &Machine::New(), &Input)
			.expect("first emit");

	assert!(First.is_empty());

	let Alpha_Marker = Read_Marker::<DriftDomain>(Root, &Input);

	assert_eq!(Alpha_Marker.Outputs.len(), 1);

	assert_eq!(
		Alpha_Marker.Outputs[0].At,
		Hosted::Derivation::Output_Identity_At(DriftDomain::ID)
	);

	let Second =
		super::super::Emit_Domain::Fn::<DriftDomain>(Root, &Machine::New(), &Input)
			.expect("second emit");

	assert!(Second.is_empty());

	let Second_Record = Captured_Stage(DriftDomain::ID);

	assert_eq!(Second_Record.Cache, Hosted::Stage::Cache_Status::Hit);

	assert_eq!(
		Second_Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Current
	);

	// The fingerprint omits the file, so the content address stays the
	// same while the typed output changes: the recorded identity row
	// cannot hide the drift.
	std::fs::write(&File, b"beta").expect("drift source");

	let Drifted =
		super::super::Emit_Domain::Fn::<DriftDomain>(Root, &Machine::New(), &Input)
			.expect("drifted emit");

	assert!(Drifted.is_empty());

	let Drifted_Record = Captured_Stage(DriftDomain::ID);

	assert_eq!(Drifted_Record.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Drifted_Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Output_Changed
	);

	let Beta_Marker = Read_Marker::<DriftDomain>(Root, &Input);

	assert_ne!(
		Beta_Marker.Outputs[0].Digest,
		Alpha_Marker.Outputs[0].Digest
	);

	assert_eq!(
		Beta_Marker.Outputs[0].Digest,
		Hosted::Derivation::Digest_Output::<DriftDomain>(&DriftOutput {
			Value: String::from("beta")
		})
		.expect("beta identity")
	);

	let Healed =
		super::super::Emit_Domain::Fn::<DriftDomain>(Root, &Machine::New(), &Input)
			.expect("healed emit");

	assert!(Healed.is_empty());

	assert_eq!(
		Captured_Stage(DriftDomain::ID).Cache,
		Hosted::Stage::Cache_Status::Hit
	);
}

use Hosted::Derivation::{Domain as _, Machine};

use super::Stage_Lock::STAGE_LOCK;

use super::Captured::CAPTURED;

use super::Capture_Guard::Struct as Capture_Guard;

use super::Captured_Stage::Fn as Captured_Stage;

use super::Read_Marker::Fn as Read_Marker;

use super::Temp::Struct as Temp;

use super::Drift::{Domain as DriftDomain, Input as DriftInput, Output as DriftOutput};
