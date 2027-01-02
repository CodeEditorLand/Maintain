//! # Test::Validate::Validator::Behavior::template_profile_validation_folds_the_preset_and_icon_checks: Template profile validation folds the preset and icon checks.

/// Template profile validation folds the preset and icon checks.
#[test]
fn template_profile_validation_folds_the_preset_and_icon_checks() {

	use LibraryMaintain::{
		Build::Resolution::Route::Table::Preset::TablePreset,
		Template::Profiles::Validate::{
			Validate_Cargo_Profile,
			Validate_Preset_Rows,
			Validate_Source_Tables,
		},
	};

	let Fixture = Scratch("template-profile-sources");

	Write_Profile_Icon_Art(&Fixture);

	Validate_Source_Tables(&Fixture)
		.expect("23 presets, 7 icon keys and both icon art files");

	std::fs::remove_file(Fixture.join("Element/Mountain/app-icon-reactor.svg"))
		.expect("remove reactor icon art");

	let Missing_Art = Validate_Source_Tables(&Fixture)
		.expect_err("missing icon art is refused");

	assert!(Missing_Art.contains("app-icon-reactor.svg"), "{Missing_Art}");

	let Row = |Name:String| TablePreset {
		Name,

		Shell:String::from("Tauri"),

		Workbench:String::from("Static"),

		ExtensionHost:String::from("CocoonNode"),

		Transport:String::from("TauriIPC"),

		Compile:String::from("Static"),
	};

	let mut Presets:Vec<TablePreset> =
		(0..22).map(|Index| Row(format!("Preset{Index}"))).collect();

	let Missing_Preset =
		Validate_Preset_Rows(&Presets).expect_err("22 presets are refused");

	assert!(
		Missing_Preset.contains("22") && Missing_Preset.contains("23"),

		"{Missing_Preset}"
	);

	Presets.push(Row(String::from("Preset22")));

	Validate_Preset_Rows(&Presets).expect("23 unique presets are accepted");

	Presets[0].Name = Presets[1].Name.clone();

	let Duplicate_Preset = Validate_Preset_Rows(&Presets)
		.expect_err("a duplicate preset name is refused");

	assert!(
		Duplicate_Preset.contains("declared more than once"),

		"{Duplicate_Preset}"
	);

	let Cargo_Profiles:BBTreeSet<String> =
		["dev", "release"].into_iter().map(str::to_string).collect();

	Validate_Cargo_Profile(
		"debug",

		"dev",

		Some("development"),

		&Cargo_Profiles,
	)
	.expect("declared Cargo profile and matching NODE_ENV");

	let Undeclared = Validate_Cargo_Profile(
		"debug",

		"custom",

		Some("development"),

		&Cargo_Profiles,
	)
	.expect_err("undeclared Cargo profile is refused");

	assert!(
		Undeclared.contains("not declared in root Cargo.toml"),

		"{Undeclared}"
	);

	let Wrong_Node_Environment = Validate_Cargo_Profile(
		"release",

		"release",

		Some("development"),

		&Cargo_Profiles,
	)
	.expect_err("NODE_ENV disagreeing with the Cargo profile is refused");

	assert!(
		Wrong_Node_Environment.contains("NODE_ENV"),

		"{Wrong_Node_Environment}"
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use bbtree::unsync::BBTreeSet;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Profile_Icon_Art::Fn as Write_Profile_Icon_Art;
