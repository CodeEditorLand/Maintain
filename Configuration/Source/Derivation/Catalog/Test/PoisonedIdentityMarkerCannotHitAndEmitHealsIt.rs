//! # Derivation::Catalog::Test::PoisonedIdentityMarkerCannotHitAndEmitHealsIt: PoisonedIdentityMarkerCannotHitAndEmitHealsIt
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

	let Temp = Temp::Create("poison");

	let Root = &Temp.Root;

	let Input = ZeroInput { Source: String::from("alpha") };

	let Machine = Machine::New();

	let Derived = Machine.Derive::<ZeroDomain>(&Input).expect("derive");

	let Identity = Identity_For::<ZeroDomain>(&Derived, &Machine);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Poisoned = Hosted::Stage::Cache::Output {
		At: Hosted::Derivation::Output_Identity_At(ZeroDomain::ID),

		Digest: Hosted::Digest::Bytes::Fn(b"poisoned"),
	};

	let Digest = Hosted::Stage::Cache::Digest_Outputs(&[Poisoned.clone()]);

	let Marker = Hosted::Stage::Cache::Marker::New(
		ZeroDomain::ID,
		&Identity,
		&Digest,
		vec![Poisoned],
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager, Root, &Identity, &Marker
	));

	let Emitted =
		super::super::Emit_Domain::Fn::<ZeroDomain>(Root, &Machine::New(), &Input)
			.expect("emit after poison");

	assert!(Emitted.is_empty());

	let Record = Captured_Stage(ZeroDomain::ID);

	assert_eq!(Record.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Output_Changed
	);

	let Healed = Read_Marker::<ZeroDomain>(Root, &Input);

	assert_eq!(
		Healed.Outputs,
		vec![
			Hosted::Derivation::Output_Identity_Row::<ZeroDomain>(
				&Derived.Value
			)
			.expect("identity row")
		]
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
