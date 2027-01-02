//! # Derivation::Catalog::Test::ConditionalArtifactsCannotBeHiddenByIdentityOnlyMarker: ConditionalArtifactsCannotBeHiddenByIdentityOnlyMarker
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

	let Temp = Temp::Create("conditional");

	let Root = &Temp.Root;

	let Quiet = ConditionalInput { Root: Root.clone(), Emit: false };

	let First = super::super::Emit_Domain::Fn::<ConditionalDomain>(
		Root,
		&Machine::New(),
		&Quiet,
	)
	.expect("quiet emit");

	assert!(First.is_empty());

	let Marker = Read_Marker::<ConditionalDomain>(Root, &Quiet);

	assert_eq!(Marker.Outputs.len(), 1);

	assert_eq!(
		Marker.Outputs[0].At,
		Hosted::Derivation::Output_Identity_At(ConditionalDomain::ID)
	);

	// The same content address now declares an artifact: the identity-only
	// marker must miss and the artifact must be written.
	let Loud = ConditionalInput { Root: Root.clone(), Emit: true };

	let Second = super::super::Emit_Domain::Fn::<ConditionalDomain>(
		Root,
		&Machine::New(),
		&Loud,
	)
	.expect("loud emit");

	assert_eq!(Second.len(), 1);

	assert_eq!(Second[0].Path, Root.join("conditional.txt"));

	assert!(Second[0].Changed);

	assert_eq!(
		std::fs::read_to_string(Root.join("conditional.txt"))
			.expect("artifact"),
		"conditional"
	);

	let Second_Record = Captured_Stage(ConditionalDomain::ID);

	assert_eq!(Second_Record.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Second_Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Output_Changed
	);

	let Marker = Read_Marker::<ConditionalDomain>(Root, &Loud);

	assert_eq!(Marker.Outputs.len(), 1);

	assert_eq!(Marker.Outputs[0].At, "conditional.txt");

	let Third = super::super::Emit_Domain::Fn::<ConditionalDomain>(
		Root,
		&Machine::New(),
		&Loud,
	)
	.expect("cached emit");

	assert_eq!(Third.len(), 1);

	assert!(!Third[0].Changed);

	let Third_Record = Captured_Stage(ConditionalDomain::ID);

	assert_eq!(Third_Record.Cache, Hosted::Stage::Cache_Status::Hit);

	assert_eq!(
		Third_Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Current
	);
}

use Hosted::Derivation::{Domain as _, Machine};

use super::Stage_Lock::STAGE_LOCK;

use super::Captured::CAPTURED;

use super::Capture_Guard::Struct as Capture_Guard;

use super::Captured_Stage::Fn as Captured_Stage;

use super::Read_Marker::Fn as Read_Marker;

use super::Temp::Struct as Temp;

use super::Conditional::{Domain as ConditionalDomain, Input as ConditionalInput};
