//! # Build::Package::Tests::Copy::Copy_Cache_Invalidates_On_Changed_Binary_Resource_And_Rest_Tree: copy cache invalidates on a changed binary, resource or Rest tree

/// Copy cache invalidates on a changed binary, resource or Rest tree.
#[test]
fn Copy_Cache_Invalidates_On_Changed_Binary_Resource_And_Rest_Tree() {
	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("cache-input");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "cache-input");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let Land = Temp.Path.join("land");

	let Binary = format!("Mountain{}", std::env::consts::EXE_SUFFIX);

	Stage::Stage_Source(&Source, &Plan).expect("first Tauri stage");

	Write_File(
		&Land,
		&format!("Target/debug/{Binary}"),
		b"mountain-executable-updated",
	);

	let (Changed_Binary, Changed_Binary_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Changed_Binary = Changed_Binary.expect("changed binary");

	assert!(
		Changed_Binary.Verification.Verified,
		"{:?}",
		Changed_Binary.Verification.Errors
	);

	assert_eq!(
		Changed_Binary_Decision.Cache,
		Hosted::Stage::Cache_Status::Miss
	);

	assert_eq!(
		Changed_Binary_Decision.Why,
		Hosted::Stage::Why_Rebuilt::Input_Changed
	);

	assert_eq!(
		std::fs::read(Package_Root.join("app").join(&Binary))
			.expect("updated binary"),
		b"mountain-executable-updated"
	);

	Write_File(
		&Land,
		"Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/index.js",
		b"module.exports = 'cocoon-updated';\n",
	);

	let (Changed_Resource, Changed_Resource_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Changed_Resource = Changed_Resource.expect("changed resource");

	assert!(
		Changed_Resource.Verification.Verified,
		"{:?}",
		Changed_Resource.Verification.Errors
	);

	assert_eq!(
		Changed_Resource_Decision.Cache,
		Hosted::Stage::Cache_Status::Miss
	);

	assert_eq!(
		Changed_Resource_Decision.Why,
		Hosted::Stage::Why_Rebuilt::Input_Changed
	);

	assert_eq!(
		std::fs::read(Package_Root.join(
			"app/Cocoon/Target/Bootstrap/Implementation/Cocoon/index.js"
		))
		.expect("updated resource"),
		b"module.exports = 'cocoon-updated';\n"
	);

	let (Rest_Source, Rest_Plan) = Rest_Stage_Source(&Temp, "cache-rest");

	let Rest_Root = PathBuf::from(&Rest_Source.Package_Root);

	let First_Rest = Stage::Stage_Source(&Rest_Source, &Rest_Plan)
		.expect("first Rest stage");

	assert!(First_Rest.Verification.Verified);

	// A file under `out/` is part of the package even though generic tree
	// digests prune that directory name.
	Write_File(
		&Land,
		"Element/Rest/Target/Microsoft/VSCode/out/main.js",
		b"main('updated');\n",
	);

	let (Changed_Rest, Changed_Rest_Decision) =
		Stage::Stage_Source_With_Decision(&Rest_Source, &Rest_Plan);

	let Changed_Rest = Changed_Rest.expect("changed Rest tree");

	assert!(
		Changed_Rest.Verification.Verified,
		"{:?}",
		Changed_Rest.Verification.Errors
	);

	assert_eq!(Changed_Rest_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Changed_Rest_Decision.Why,
		Hosted::Stage::Why_Rebuilt::Input_Changed
	);

	assert_eq!(
		std::fs::read(Rest_Root.join("app/out/main.js")).expect("updated out"),
		b"main('updated');\n"
	);
}

use std::path::PathBuf;

use crate::Build::Package::Stage;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Scratch::Write_File::Fn as Write_File;
use crate::Build::Package::Tests::Support::Source::Rest_Stage_Source::Fn as Rest_Stage_Source;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
