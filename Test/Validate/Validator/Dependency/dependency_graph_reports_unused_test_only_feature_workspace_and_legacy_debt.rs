//! # Test::Validate::Validator::Dependency::dependency_graph_reports_unused_test_only_feature_workspace_and_legacy_debt: Dependency graph reports unused test only feature workspace and legacy debt.

/// Dependency graph reports unused test only feature workspace and legacy debt.
#[test]
fn dependency_graph_reports_unused_test_only_feature_workspace_and_legacy_debt()

{

	use Check::Dependency_Graph::{Baseline_Relative, Findings, Run, Scan};

	let Fixture = Scratch("dependency-graph");

	Write_Fixture(
		&Fixture,

		"Cargo.toml",

		r#"[workspace]
members = ["Crate"]
[workspace.dependencies]
Used = { path = "Crate" }
UnusedNormal = { path = "Crate" }
OptionalUsed = { path = "Crate" }
TestOnly = { path = "Crate" }
Leaky = { path = "Crate" }
BadDefault = { path = "Crate" }
UsedDev = { path = "Crate" }
UnusedDev = { path = "Crate" }
UsedBuild = { path = "Crate" }
UnusedBuild = { path = "Crate" }
BuildOnlyIncluded = { path = "Crate" }
Unreferenced = { path = "Crate" }
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Cargo.toml",

		r#"[package]
name = "Crate"
version = "0.0.0"
edition = "2021"
build = "Configuration/Build.rs"

[features]
default = []
Alpha = ["dep:OptionalUsed"]
Broken = ["dep:Missing", "Ghost/Feat", "NoSuchFeature"]
Dead = []
Reach = ["Alpha"]

[dependencies]
Used = { workspace = true }
UnusedNormal = { workspace = true }
OptionalUsed = { workspace = true, optional = true }
TestOnly = { workspace = true }
Leaky = { workspace = true }
MissingWs = { workspace = true }
BadDefault = { workspace = true, default-features = false }
sha2 = "0.10"
oxc_parser = "0.1"

[dev-dependencies]
UsedDev = { workspace = true }
UnusedDev = { workspace = true }

[build-dependencies]
UsedBuild = { workspace = true }
UnusedBuild = { workspace = true }
BuildOnlyIncluded = { workspace = true }

[[test]]
name = "Integration"
path = "Test/Integration.rs"
required-features = ["MissingReq"]
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Library.rs",

		r#"#[cfg(feature = "Alpha")]
fn Use() {
	let _ = Used::X;
	let _ = BadDefault::Z;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Test/Integration.rs",

		r#"fn T() {
	let _ = TestOnly::A;
	let _ = Leaky::B;
	let _ = UsedDev::C;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Build.rs",

		r#"fn Main() {
	let _ = UsedBuild::D;
	#[path = "../Included.rs"]
	mod Included;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Included.rs",

		"fn I() { let _ = BuildOnlyIncluded::E; }\n",
	);

	let Findings:Findings = Scan(&Fixture).expect("scan fixture");

	assert!(Findings.Unused.iter().any(|Each| Each.contains("UnusedNormal")));

	assert!(Findings.Unused.iter().any(|Each| Each.contains("UnusedDev")));

	assert!(Findings.Unused.iter().any(|Each| Each.contains("UnusedBuild")));

	assert!(!Findings.Unused.iter().any(|Each| Each.contains("UsedBuild")));

	assert!(
		!Findings.Unused.iter().any(|Each| Each.contains("BuildOnlyIncluded"))
	);

	assert!(Findings.Test_Only.iter().any(|Each| Each.contains("TestOnly")));

	assert!(Findings.Test_Only.iter().any(|Each| Each.contains("Leaky")));

	assert!(
		Findings
			.Feature_Problems
			.iter()
			.any(|Each| Each.contains("dep:Missing"))
	);

	assert!(
		Findings
			.Feature_Problems
			.iter()
			.any(|Each| Each.contains("Ghost/Feat"))
	);

	assert!(
		Findings
			.Feature_Problems
			.iter()
			.any(|Each| Each.contains("NoSuchFeature"))
	);

	assert!(
		Findings
			.Feature_Problems
			.iter()
			.any(|Each| Each.contains("MissingReq"))
	);

	assert!(
		Findings
			.Workspace_Problems
			.iter()
			.any(|Each| Each.contains("MissingWs"))
	);

	assert!(
		Findings
			.Workspace_Problems
			.iter()
			.any(|Each| Each.contains("BadDefault"))
	);

	assert!(Findings.Dead_Features.iter().any(|Each| Each.contains("`Dead`")));

	assert!(
		!Findings.Dead_Features.iter().any(|Each| Each.contains("`Alpha`"))
	);

	assert!(
		Findings
			.Unreferenced_Workspace
			.iter()
			.any(|Each| Each == "Unreferenced")
	);

	assert_eq!(Findings.Legacy_Direct, 2, "{:?}", Findings.Legacy_Samples);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let First = Run(&Options);

	assert_eq!(First.Counts().Error, 0);

	assert!(First.Results.iter().any(|Each| Each.Check == "ratchet baseline"));

	let Update = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),

		Update_Baseline:true,
		..Options::ValidateModelOptionsRow::default()
	};

	let _ = Run(&Update);

	assert!(Fixture.join(Baseline_Relative).is_file());

	let Second = Run(&Options);

	assert_eq!(Second.Counts().Error, 0);

	assert!(
		!Second.Results.iter().any(|Each| Each.Check.contains("regressed"))
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::Options;
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
