//! # Build::Package::Tests::Copy::Copy_Cache_Rebuilds_On_Missing_Or_Changed_App_Output: copy cache rebuilds on a missing or changed app output

/// Copy cache rebuilds on a missing or changed app output.
#[test]
fn Copy_Cache_Rebuilds_On_Missing_Or_Changed_App_Output() {
	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("cache-output");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "cache-output");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let App_Root = Package_Root.join("app");

	Stage::Stage_Source(&Source, &Plan).expect("first stage");

	let Resource = App_Root.join("Favicon/favicon.ico");

	assert!(Resource.is_file());

	std::fs::remove_file(&Resource).expect("remove app resource");

	let (Restored, Restored_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Restored = Restored.expect("restore removed output");

	assert!(
		Restored.Verification.Verified,
		"{:?}",
		Restored.Verification.Errors
	);

	assert_eq!(Restored_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Restored_Decision.Why,
		Hosted::Stage::Why_Rebuilt::Output_Changed
	);

	assert_eq!(std::fs::read(&Resource).expect("restored resource"), b"icon");

	Write_File(&App_Root, "Favicon/favicon.ico", b"tampered");

	let (Repaired, Repaired_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Repaired = Repaired.expect("repair changed output");

	assert!(
		Repaired.Verification.Verified,
		"{:?}",
		Repaired.Verification.Errors
	);

	assert_eq!(Repaired_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Repaired_Decision.Why,
		Hosted::Stage::Why_Rebuilt::Output_Changed
	);

	assert_eq!(std::fs::read(&Resource).expect("repaired resource"), b"icon");

	Write_File(&App_Root, "out/extra.js", b"extra();\n");

	let (Cleaned, Cleaned_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Cleaned = Cleaned.expect("clean added output");

	assert!(Cleaned.Verification.Verified, "{:?}", Cleaned.Verification.Errors);

	assert_eq!(Cleaned_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Cleaned_Decision.Why,
		Hosted::Stage::Why_Rebuilt::Output_Changed
	);

	assert!(!App_Root.join("out/extra.js").exists());

	std::fs::remove_dir_all(&App_Root).expect("remove app root");

	let (Rebuilt, Rebuilt_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Rebuilt = Rebuilt.expect("rebuild missing app root");

	assert!(Rebuilt.Verification.Verified, "{:?}", Rebuilt.Verification.Errors);

	assert_eq!(Rebuilt_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Rebuilt_Decision.Why,
		Hosted::Stage::Why_Rebuilt::Output_Missing
	);

	assert!(App_Root.join("Favicon/favicon.ico").is_file());
}

use std::path::PathBuf;

use crate::Build::Package::Stage;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Scratch::Write_File::Fn as Write_File;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
