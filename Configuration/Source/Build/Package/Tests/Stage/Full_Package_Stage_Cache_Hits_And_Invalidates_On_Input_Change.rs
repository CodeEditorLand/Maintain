//! # Build::Package::Tests::Stage::Full_Package_Stage_Cache_Hits_And_Invalidates_On_Input_Change: full package stage cache hits and invalidates on an input change

/// Full package stage cache hits and invalidates on an input change.
#[test]
fn Full_Package_Stage_Cache_Hits_And_Invalidates_On_Input_Change() {
	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("stage-cache");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "stage-cache");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let Land = Temp.Path.join("land");

	let (First, First_Copy, First_Stage) =
		Stage::Stage_Source_With_Decisions(&Source, &Plan);

	let First = First.expect("first stage");

	assert!(First.Verification.Verified, "{:?}", First.Verification.Errors);

	assert_eq!(First_Copy.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(First_Stage.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(First_Stage.Why, Hosted::Stage::Why_Rebuilt::Cold);

	assert!(First_Stage.Changed);

	assert!(First_Stage.Input_Digest.is_some());

	assert!(First_Stage.Output_Digest.is_some());

	let Manifest_Bytes =
		std::fs::read(Package_Root.join("BUILD.json")).expect("manifest bytes");

	let Sums_Bytes =
		std::fs::read(Package_Root.join("SHA256SUMS.txt")).expect("sums bytes");

	let (Second, Second_Copy, Second_Stage) =
		Stage::Stage_Source_With_Decisions(&Source, &Plan);

	let Second = Second.expect("second stage");

	assert_eq!(Second_Copy.Cache, Hosted::Stage::Cache_Status::Hit);

	assert_eq!(Second_Stage.Cache, Hosted::Stage::Cache_Status::Hit);

	assert_eq!(Second_Stage.Why, Hosted::Stage::Why_Rebuilt::Current);

	assert!(!Second_Stage.Changed);

	assert_eq!(Second_Stage.Input_Digest, First_Stage.Input_Digest);

	assert_eq!(Second_Stage.Output_Digest, First_Stage.Output_Digest);

	assert_eq!(Second.Manifest.Created_At, First.Manifest.Created_At);

	assert_eq!(Second.Manifest_SHA256, First.Manifest_SHA256);

	assert_eq!(Second.Sums_SHA256, First.Sums_SHA256);

	assert_eq!(Second.Verification, First.Verification);

	assert_eq!(
		std::fs::read(Package_Root.join("BUILD.json")).expect("manifest bytes"),
		Manifest_Bytes
	);

	assert_eq!(
		std::fs::read(Package_Root.join("SHA256SUMS.txt")).expect("sums bytes"),
		Sums_Bytes
	);

	// A tampered manifest is repaired from the verified object or re-emitted;
	// the package is verified again in either case.
	Write_File(&Package_Root, "BUILD.json", b"{}\n");

	let (Repaired, _, Repaired_Stage) =
		Stage::Stage_Source_With_Decisions(&Source, &Plan);

	let Repaired = Repaired.expect("repaired stage");

	assert!(
		Repaired.Verification.Verified,
		"{:?}",
		Repaired.Verification.Errors
	);

	assert!(matches!(
		Repaired_Stage.Cache,
		Hosted::Stage::Cache_Status::Hit | Hosted::Stage::Cache_Status::Miss
	));

	// A real input change invalidates the full package stage identity.
	Write_File(
		&Land,
		"Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/index.js",
		b"module.exports = 'cocoon-updated';\n",
	);

	let (Changed, Changed_Copy, Changed_Stage) =
		Stage::Stage_Source_With_Decisions(&Source, &Plan);

	let Changed = Changed.expect("changed input stage");

	assert!(Changed.Verification.Verified, "{:?}", Changed.Verification.Errors);

	assert_eq!(Changed_Copy.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Changed_Copy.Why, Hosted::Stage::Why_Rebuilt::Input_Changed);

	assert_eq!(Changed_Stage.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Changed_Stage.Why, Hosted::Stage::Why_Rebuilt::Input_Changed);

	assert!(Changed_Stage.Changed);

	assert_ne!(Changed_Stage.Input_Digest, First_Stage.Input_Digest);
}

use std::path::PathBuf;

use crate::Build::Package::Stage;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Scratch::Write_File::Fn as Write_File;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
