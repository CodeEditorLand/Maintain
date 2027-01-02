//! # Derivation::Catalog::Test::ZeroArtifactWithoutOutputIdentityStaysUncached: ZeroArtifactWithoutOutputIdentityStaysUncached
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

	let Temp = Temp::Create("opaque");

	let Root = &Temp.Root;

	let Input = String::from("opaque");

	let First =
		super::super::Emit_Domain::Fn::<OpaqueDomain>(Root, &Machine::New(), &Input)
			.expect("first emit");

	assert!(First.is_empty());

	let First_Record = Captured_Stage(OpaqueDomain::ID);

	assert_eq!(First_Record.Cache, Hosted::Stage::Cache_Status::Uncached);

	assert_eq!(
		First_Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Always_Run
	);

	assert_eq!(First_Record.Output_Digest, None);

	let Machine = Machine::New();

	let Derived = Machine.Derive::<OpaqueDomain>(&Input).expect("derive");

	let Identity = Identity_For::<OpaqueDomain>(&Derived, &Machine);

	let Key = Identity.Key().expect("identity key");

	assert!(matches!(
		Hosted::Stage::Cache::Manager_Of(Root)
			.Read::<Hosted::Stage::Cache::Marker>(&Key),
		Hosted::Cache::Manager::Read::Miss
	));

	let Second =
		super::super::Emit_Domain::Fn::<OpaqueDomain>(Root, &Machine::New(), &Input)
			.expect("second emit");

	assert!(Second.is_empty());

	let Second_Record = Captured_Stage(OpaqueDomain::ID);

	assert_eq!(Second_Record.Cache, Hosted::Stage::Cache_Status::Uncached);

	assert_eq!(
		Second_Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Always_Run
	);
}

use Hosted::Derivation::{Domain as _, Machine};

use super::Stage_Lock::STAGE_LOCK;

use super::Captured::CAPTURED;

use super::Capture_Guard::Struct as Capture_Guard;

use super::Captured_Stage::Fn as Captured_Stage;

use super::Identity_For::Fn as Identity_For;

use super::Temp::Struct as Temp;

use super::Opaque::Domain as OpaqueDomain;
