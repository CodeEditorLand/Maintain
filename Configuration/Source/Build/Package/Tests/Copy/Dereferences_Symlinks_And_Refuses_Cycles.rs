//! # Build::Package::Tests::Copy::Dereferences_Symlinks_And_Refuses_Cycles: stage dereferences symlinks and refuses symlink cycles

/// Stage dereferences symlinks and refuses symlink cycles.
#[test]
fn Dereferences_Symlinks_And_Refuses_Cycles() {
	let Temp = Temp::New("stage-symlink");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "symlink");

	let Land = Temp.Path.join("land");

	let Resource =
		Land.join("Element/Cocoon/Target/Bootstrap/Implementation/Cocoon");

	let Real = Resource.join("real.txt");

	std::fs::write(&Real, b"real-content").expect("real file");

	if !Create_Symlink_File(&Real, &Resource.join("link.txt")) {
		return;
	}

	let Staged = Stage::Stage_Source(&Source, &Plan).expect("stage symlink");

	assert!(Staged.Verification.Verified, "{:?}", Staged.Verification.Errors);

	let Copied = PathBuf::from(&Source.Package_Root)
		.join("app/Cocoon/Target/Bootstrap/Implementation/Cocoon/link.txt");

	assert_eq!(
		std::fs::read(&Copied).expect("copied symlink target"),
		b"real-content"
	);

	if !Create_Symlink_Dir(&Resource, &Resource.join("loop")) {
		return;
	}

	let Cause = Stage::Stage_Source(&Source, &Plan).unwrap_err();

	assert!(Cause.contains("cycle"), "{Cause}");
}

use std::path::PathBuf;

use crate::Build::Package::Stage;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
use crate::Build::Package::Tests::Support::Symlink::Create_Symlink_Dir::Fn as Create_Symlink_Dir;
use crate::Build::Package::Tests::Support::Symlink::Create_Symlink_File::Fn as Create_Symlink_File;
