//! # Build::Package::Tests::Stage::Skips_Unchanged_Package_Copy_And_Still_Verifies: stage skips an unchanged app copy and still verifies the package

/// Stage skips an unchanged app copy and still verifies the package.
#[test]
fn Skips_Unchanged_Package_Copy_And_Still_Verifies() {
	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("cache-hit");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "cache-hit");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let (First, First_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let First = First.expect("first stage");

	assert!(First.Verification.Verified, "{:?}", First.Verification.Errors);

	assert_eq!(First_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(First_Decision.Why, Hosted::Stage::Why_Rebuilt::Cold);

	// A hit skips only the app copy: manifest emit, atomic write and package
	// verification must still recreate both package-root files and verify.
	std::fs::remove_file(Package_Root.join("BUILD.json"))
		.expect("remove BUILD.json");

	std::fs::remove_file(Package_Root.join("SHA256SUMS.txt"))
		.expect("remove SHA256SUMS.txt");

	let (Second, Second_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Second = Second.expect("second stage");

	assert_eq!(Second_Decision.Cache, Hosted::Stage::Cache_Status::Hit);

	assert_eq!(Second_Decision.Why, Hosted::Stage::Why_Rebuilt::Current);

	assert!(Second.Verification.Verified, "{:?}", Second.Verification.Errors);

	assert_eq!(Second.Verification.Sums.Entries as usize, Second.Sums_Entries);

	assert!(Package_Root.join("BUILD.json").is_file());

	assert!(Package_Root.join("SHA256SUMS.txt").is_file());

	assert_eq!(First.Sums_Entries, Second.Sums_Entries);
}

use std::path::PathBuf;

use crate::Build::Package::Stage;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
