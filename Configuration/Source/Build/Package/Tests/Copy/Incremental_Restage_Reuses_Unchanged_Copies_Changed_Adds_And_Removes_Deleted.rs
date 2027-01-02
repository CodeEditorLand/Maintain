//! # Build::Package::Tests::Copy::Incremental_Restage_Reuses_Unchanged_Copies_Changed_Adds_And_Removes_Deleted: incremental restage reuses unchanged copies, adds changed files and removes deleted ones

/// Incremental restage reuses unchanged copies, adds changed files and removes deleted ones.
#[test]
fn Incremental_Restage_Reuses_Unchanged_Copies_Changed_Adds_And_Removes_Deleted()
 {
	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("incremental");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "incremental");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let Land = Temp.Path.join("land");

	let Binary = format!("Mountain{}", std::env::consts::EXE_SUFFIX);

	let (First, First_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let First = First.expect("first stage");

	assert!(First.Verification.Verified, "{:?}", First.Verification.Errors);

	assert_eq!(First_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(First_Decision.Why, Hosted::Stage::Why_Rebuilt::Cold);

	assert_eq!(First_Decision.Copied, 4);

	assert_eq!(First_Decision.Reused, 0);

	assert_eq!(First_Decision.Removed, 0);

	// One changed resource: only that file is copied; the binary, node and
	// unchanged resource are reused from the previous app tree by digest.
	Write_File(
		&Land,
		"Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/index.js",
		b"module.exports = 'cocoon-incremental';\n",
	);

	let (Changed, Changed_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Changed = Changed.expect("changed resource restage");

	assert!(Changed.Verification.Verified, "{:?}", Changed.Verification.Errors);

	assert_eq!(Changed_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Changed_Decision.Why, Hosted::Stage::Why_Rebuilt::Input_Changed);

	assert_eq!(Changed_Decision.Reused, 3);

	assert_eq!(Changed_Decision.Copied, 1);

	assert_eq!(Changed_Decision.Removed, 0);

	assert_eq!(
		std::fs::read(Package_Root.join(
			"app/Cocoon/Target/Bootstrap/Implementation/Cocoon/index.js"
		))
		.expect("updated resource"),
		b"module.exports = 'cocoon-incremental';\n"
	);

	// A new source file is copied while the existing four are reused.
	Write_File(
		&Land,
		"Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/extra.js",
		b"extra();\n",
	);

	let (Added, Added_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Added = Added.expect("added resource restage");

	assert!(Added.Verification.Verified, "{:?}", Added.Verification.Errors);

	assert_eq!(Added_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Added_Decision.Why, Hosted::Stage::Why_Rebuilt::Input_Changed);

	assert_eq!(Added_Decision.Reused, 4);

	assert_eq!(Added_Decision.Copied, 1);

	assert_eq!(Added_Decision.Removed, 0);

	assert!(
		Package_Root
			.join("app/Cocoon/Target/Bootstrap/Implementation/Cocoon/extra.js")
			.is_file()
	);

	// Removing the source file drops it from app/ on the atomic swap.
	std::fs::remove_file(Land.join(
		"Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/extra.js",
	))
	.expect("remove source extra");

	let (Deleted, Deleted_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Deleted = Deleted.expect("deleted resource restage");

	assert!(Deleted.Verification.Verified, "{:?}", Deleted.Verification.Errors);

	assert_eq!(Deleted_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Deleted_Decision.Why, Hosted::Stage::Why_Rebuilt::Input_Changed);

	assert_eq!(Deleted_Decision.Reused, 4);

	assert_eq!(Deleted_Decision.Copied, 0);

	assert_eq!(Deleted_Decision.Removed, 1);

	assert!(
		!Package_Root
			.join("app/Cocoon/Target/Bootstrap/Implementation/Cocoon/extra.js")
			.exists()
	);

	assert!(Package_Root.join("app").join(&Binary).is_file());

	assert!(Package_Root.join("app/Favicon/favicon.ico").is_file());
}

use std::path::PathBuf;

use crate::Build::Package::Stage;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Scratch::Write_File::Fn as Write_File;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
