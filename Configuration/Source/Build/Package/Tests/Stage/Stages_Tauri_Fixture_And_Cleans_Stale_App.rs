//! # Build::Package::Tests::Stage::Stages_Tauri_Fixture_And_Cleans_Stale_App: stage materializes the Tauri fixture and cleans a stale app file

/// Stage materializes the Tauri fixture and cleans a stale app file.
#[test]
fn Stages_Tauri_Fixture_And_Cleans_Stale_App() {
	let Temp = Temp::New("stage-tauri");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "tauri");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let Staged = Stage::Stage_Source(&Source, &Plan).expect("stage Tauri");

	assert!(Staged.Verification.Verified, "{:?}", Staged.Verification.Errors);

	assert_eq!(Staged.Manifest.Source, "Tauri");

	assert_eq!(Staged.Manifest.Variant, "Bundled");

	assert_eq!(Staged.Manifest.Flavor, "Bundled");

	assert_eq!(Staged.Manifest.Map_Kind, "tauriResources");

	assert!(Staged.Manifest.Executable.is_some());

	assert!(Staged.Manifest.Executable_SHA256.is_some());

	assert_eq!(Staged.Verification.Sums.Entries as usize, Staged.Sums_Entries);

	assert!(Package_Root.join("BUILD.json").is_file());

	assert!(Package_Root.join("SHA256SUMS.txt").is_file());

	let Binary = format!("Mountain{}", std::env::consts::EXE_SUFFIX);

	assert!(Package_Root.join("app").join(&Binary).is_file());

	assert!(Package_Root.join("app").join(&Source.Node.Name).is_file());

	assert!(
		Package_Root
			.join("app/Cocoon/Target/Bootstrap/Implementation/Cocoon/index.js")
			.is_file()
	);

	assert!(Package_Root.join("app/Favicon/favicon.ico").is_file());

	// A stale app file and a file outside app/ survive the first stage.
	Write_File(&Package_Root, "app/stale.txt", b"stale");

	Write_File(&Package_Root, "keep.txt", b"keep");

	let Again = Stage::Stage_Source(&Source, &Plan).expect("restage Tauri");

	assert!(Again.Verification.Verified, "{:?}", Again.Verification.Errors);

	assert!(!Package_Root.join("app/stale.txt").exists());

	assert!(Package_Root.join("keep.txt").is_file());
}

use std::path::PathBuf;

use crate::Build::Package::Stage;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Scratch::Write_File::Fn as Write_File;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
