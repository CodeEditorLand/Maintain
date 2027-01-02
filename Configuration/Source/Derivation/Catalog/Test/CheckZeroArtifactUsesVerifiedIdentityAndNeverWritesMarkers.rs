//! # Derivation::Catalog::Test::CheckZeroArtifactUsesVerifiedIdentityAndNeverWritesMarkers: CheckZeroArtifactUsesVerifiedIdentityAndNeverWritesMarkers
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

	let Temp = Temp::Create("zero-check");

	let Root = &Temp.Root;

	let Input = ZeroInput { Source: String::from("alpha") };

	let Cold =
		super::super::Check_Domain::Fn::<ZeroDomain>(Root, &Machine::New(), &Input)
			.expect("cold check");

	assert!(Cold.is_empty());

	let Check_Stage = format!("{}.Check", ZeroDomain::ID);

	let Cold_Record = Captured_Stage(&Check_Stage);

	assert_eq!(Cold_Record.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Cold_Record.Why_Rebuilt, Hosted::Stage::Why_Rebuilt::Cold);

	let Machine = Machine::New();

	let Derived = Machine.Derive::<ZeroDomain>(&Input).expect("derive");

	let Identity = Identity_For::<ZeroDomain>(&Derived, &Machine);

	let Key = Identity.Key().expect("identity key");

	assert!(matches!(
		Hosted::Stage::Cache::Manager_Of(Root)
			.Read::<Hosted::Stage::Cache::Marker>(&Key),
		Hosted::Cache::Manager::Read::Miss
	));

	let _ = super::super::Emit_Domain::Fn::<ZeroDomain>(Root, &Machine::New(), &Input)
		.expect("emit");

	let Warm =
		super::super::Check_Domain::Fn::<ZeroDomain>(Root, &Machine::New(), &Input)
			.expect("warm check");

	assert!(Warm.is_empty());

	let Warm_Record = Captured_Stage(&Check_Stage);

	assert_eq!(Warm_Record.Cache, Hosted::Stage::Cache_Status::Hit);

	assert_eq!(
		Warm_Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Current
	);

	let Marker = Read_Marker::<ZeroDomain>(Root, &Input);

	assert_eq!(Warm_Record.Output_Digest, Some(Marker.Output_Digest));

	let Opaque = super::super::Check_Domain::Fn::<OpaqueDomain>(
		Root,
		&Machine::New(),
		&String::from("opaque"),
	)
	.expect("opaque check");

	assert!(Opaque.is_empty());

	let Opaque_Record =
		Captured_Stage(&format!("{}.Check", OpaqueDomain::ID));

	assert_eq!(Opaque_Record.Cache, Hosted::Stage::Cache_Status::Uncached);

	assert_eq!(
		Opaque_Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Always_Run
	);
}

use Hosted::Derivation::{Domain as _, Machine};

use super::Stage_Lock::STAGE_LOCK;

use super::Captured::CAPTURED;

use super::Capture_Guard::Struct as Capture_Guard;

use super::Captured_Stage::Fn as Captured_Stage;

use super::Read_Marker::Fn as Read_Marker;

use super::Identity_For::Fn as Identity_For;

use super::Temp::Struct as Temp;

use super::Zero::{Domain as ZeroDomain, Input as ZeroInput};

use super::Opaque::Domain as OpaqueDomain;
