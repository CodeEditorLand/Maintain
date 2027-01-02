//! # Test::Validate::Validator::Contract::tauri_configuration_workspace_inheritance_requires_default_features_false: Tauri configuration workspace inheritance requires default features false.

/// Tauri configuration workspace inheritance requires default features false.
#[test]
fn tauri_configuration_workspace_inheritance_requires_default_features_false() {

	use Check::Tauri_Config::Run;

	let Fixture = Scratch("tauri-configuration");

	let Required_Features = "[\"common-controls-v6\", \"custom-protocol\", \"image-png\", \"tray-icon\", \"wry\"]";

	let Write_Manifest = |Member_Default_Features:&str| {
		Write_Fixture(
			&Fixture,

			"Element/Mountain/Cargo.toml",

			&format!(
				"[package]\nname = \"Mountain\"\nversion = \"0.1.0\"\n\n[dependencies]\ntauri = {{ workspace = true{Member_Default_Features}, features = {Required_Features} }}\n\n[features]\ndefault = []\n"
			),
		);
	};

	let Write_Root = |Root_Tauri:&str| {
		Write_Fixture(
			&Fixture,

			"Cargo.toml",

			&format!("[workspace.dependencies]\n{Root_Tauri}\n"),
		);
	};

	Write_Fixture(
		&Fixture,

		"Dependency/Tauri/Dependency/Tauri/crates/tauri/Cargo.toml",

		"[package]\nname = \"tauri\"\nversion = \"2.0.0\"\n\n[features]\ncommon-controls-v6 = []\ncustom-protocol = []\nimage-png = []\ntray-icon = []\nwry = []\n",
	);

	for Relative in [
		"Element/Mountain/tauri.conf.json",

		"Element/Mountain/tauri.conf.prod.json",

		"Element/Mountain/tauri.microsoftstore.conf.json",
	] {
		Write_Fixture(
			&Fixture,

			Relative,

			"{\"app\":{},\"build\":{},\"bundle\":{},\"identifier\":\"land.mountain\",\"productName\":\"Mountain\",\"version\":\"0.1.0\"}\n",
		);
	}

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Check_Name = "Mountain's tauri dependency disables default features (keeps dynamic-acl out)";

	let Row = |Outcome:&Report::Report| {
		Outcome
			.Results
			.iter()
			.find(|Each| Each.Check == Check_Name)
			.cloned()
			.expect("default-features check row")
	};

	// workspace = true inherits false from [workspace.dependencies] tauri.
	Write_Root("tauri = { version = \"2\", default-features = false }");

	Write_Manifest("");

	let Inherited_False = Run(&Options);

	assert_eq!(
		Inherited_False.Counts().Error,

		0,

		"{:?}",

		Inherited_False.Results
	);

	let Inherited_False_Row = Row(&Inherited_False);

	assert_eq!(Inherited_False_Row.Level, Report::Level::Pass);

	assert!(
		Inherited_False_Row.Detail.contains(
			"default-features=false (inherited from workspace.dependencies.tauri)"
		),

		"{}",

		Inherited_False_Row.Detail
	);

	// workspace = true inherits true from [workspace.dependencies] tauri.
	Write_Root("tauri = { version = \"2\", default-features = true }");

	let Inherited_True = Run(&Options);

	assert_eq!(
		Inherited_True.Counts().Error,

		1,

		"{:?}",

		Inherited_True.Results
	);

	let Inherited_True_Row = Row(&Inherited_True);

	assert_eq!(Inherited_True_Row.Level, Report::Level::Error);

	assert!(
		Inherited_True_Row.Detail.contains(
			"default-features=true (inherited from workspace.dependencies.tauri)"
		),

		"{}",

		Inherited_True_Row.Detail
	);

	// An absent workspace default-features is undefined and fails the check.
	Write_Root("tauri = { version = \"2\" }");

	let Inherited_Absent = Run(&Options);

	assert_eq!(
		Inherited_Absent.Counts().Error,

		1,

		"{:?}",

		Inherited_Absent.Results
	);

	let Inherited_Absent_Row = Row(&Inherited_Absent);

	assert_eq!(Inherited_Absent_Row.Level, Report::Level::Error);

	assert!(
		Inherited_Absent_Row.Detail.contains(
			"default-features=undefined (inherited from workspace.dependencies.tauri)"
		),

		"{}",

		Inherited_Absent_Row.Detail
	);

	// An explicit member default-features = false wins over a true workspace
	// value.
	Write_Root("tauri = { version = \"2\", default-features = true }");

	Write_Manifest(", default-features = false");

	let Explicit_False = Run(&Options);

	assert_eq!(
		Explicit_False.Counts().Error,

		0,

		"{:?}",

		Explicit_False.Results
	);

	let Explicit_False_Row = Row(&Explicit_False);

	assert_eq!(Explicit_False_Row.Level, Report::Level::Pass);

	assert!(
		Explicit_False_Row.Detail.contains("default-features=false")
			&& !Explicit_False_Row
				.Detail
				.contains("inherited from workspace.dependencies.tauri"),

		"{}",

		Explicit_False_Row.Detail
	);

	// An explicit member default-features = true wins over a false workspace
	// value.
	Write_Root("tauri = { version = \"2\", default-features = false }");

	Write_Manifest(", default-features = true");

	let Explicit_True = Run(&Options);

	assert_eq!(Explicit_True.Counts().Error, 1, "{:?}", Explicit_True.Results);

	let Explicit_True_Row = Row(&Explicit_True);

	assert_eq!(Explicit_True_Row.Level, Report::Level::Error);

	assert!(
		Explicit_True_Row.Detail.contains("default-features=true")
			&& !Explicit_True_Row
				.Detail
				.contains("inherited from workspace.dependencies.tauri"),

		"{}",

		Explicit_True_Row.Detail
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
