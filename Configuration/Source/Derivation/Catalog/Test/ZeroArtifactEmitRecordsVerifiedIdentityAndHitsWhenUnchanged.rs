//! # Derivation::Catalog::Test::ZeroArtifactEmitRecordsVerifiedIdentityAndHitsWhenUnchanged: ZeroArtifactEmitRecordsVerifiedIdentityAndHitsWhenUnchanged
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

	let Temp = Temp::Create("zero-hit");

	let Root = &Temp.Root;

	let Input = ZeroInput { Source: String::from("alpha") };

	let First =
		super::super::Emit_Domain::Fn::<ZeroDomain>(Root, &Machine::New(), &Input)
			.expect("first emit");

	assert!(First.is_empty());

	let Derived =
		Machine::New().Derive::<ZeroDomain>(&Input).expect("derive");

	let Expected = Hosted::Derivation::Output_Identity_Row::<ZeroDomain>(
		&Derived.Value,
	)
	.expect("identity row");

	let Marker = Read_Marker::<ZeroDomain>(Root, &Input);

	assert_eq!(Marker.Outputs, vec![Expected.clone()]);

	assert_eq!(
		Marker.Output_Digest,
		Hosted::Stage::Cache::Digest_Outputs(&[Expected])
	);

	let First_Record = Captured_Stage(ZeroDomain::ID);

	assert_eq!(First_Record.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(First_Record.Why_Rebuilt, Hosted::Stage::Why_Rebuilt::Cold);

	assert_eq!(
		First_Record.Output_Digest,
		Some(Marker.Output_Digest.clone())
	);

	assert!(First_Record.Success);

	let Second =
		super::super::Emit_Domain::Fn::<ZeroDomain>(Root, &Machine::New(), &Input)
			.expect("second emit");

	assert!(Second.is_empty());

	let Second_Record = Captured_Stage(ZeroDomain::ID);

	assert_eq!(Second_Record.Cache, Hosted::Stage::Cache_Status::Hit);

	assert_eq!(
		Second_Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Current
	);

	assert_eq!(Second_Record.Output_Digest, Some(Marker.Output_Digest));
}

use Hosted::Derivation::{Domain as _, Machine};

use super::Stage_Lock::STAGE_LOCK;

use super::Captured::CAPTURED;

use super::Capture_Guard::Struct as Capture_Guard;

use super::Captured_Stage::Fn as Captured_Stage;

use super::Read_Marker::Fn as Read_Marker;

use super::Temp::Struct as Temp;

use super::Zero::{Domain as ZeroDomain, Input as ZeroInput};
