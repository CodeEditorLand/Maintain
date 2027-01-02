//! # Test::Validate::Validator::Dependency::dependency_graph_classifies_test_scope_by_module_structure_and_integration_directory: Dependency graph classifies test scope by module structure and integration directory.

/// Dependency graph classifies test scope by module structure and integration directory.
#[test]
fn dependency_graph_classifies_test_scope_by_module_structure_and_integration_directory()

 {

	use Check::Dependency_Graph::Scan;

	let Fixture = Scratch("dependency-graph-test-scope");

	Write_Fixture(
		&Fixture,

		"Cargo.toml",

		r#"[workspace]
members = ["Crate"]
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Cargo.toml",

		r#"[package]
name = "Crate"
version = "0.0.0"
edition = "2021"

[lib]
path = "Configuration/Source/Library.rs"

[features]
TestStage = []

[dependencies]
NormalModule = "1"
FeatureModule = "1"
CfgModuleOnly = "1"
PathTestOnly = "1"
IntegrationOnly = "1"
DefaultTestsOnly = "1"
InlineTestOnly = "1"
UnusedNormal = "1"

[dev-dependencies]
DevUsed = "1"
CfgDevUsed = "1"
InlineDevUsed = "1"

[[test]]
name = "Integration"
path = "Test/Integration.rs"
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Library.rs",

		r#"pub mod Test;

pub mod FeatureTest;

pub mod Terminal;

#[cfg(test)]
mod UnitTest;

#[cfg(test)]
mod Inline {
	fn Test() {
		let _ = InlineTestOnly::X;
		let _ = InlineDevUsed::X;
	}
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Test.rs",

		"pub mod Scenario;\n",
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Test/Scenario.rs",

		"pub mod Adapter;\n",
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Test/Scenario/Adapter.rs",

		"pub mod HTTP;\n",
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Test/Scenario/Adapter/HTTP.rs",

		r#"pub fn Use() {
	let _ = NormalModule::X;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/FeatureTest.rs",

		r#"pub fn Use() {
	let _ = FeatureModule::X;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/UnitTest.rs",

		r#"fn Test() {
	let _ = CfgModuleOnly::X;
	let _ = CfgDevUsed::X;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Terminal.rs",

		r#"#[cfg(test)]
#[path = "Terminal/Test.rs"]
pub mod Test;
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Terminal/Test.rs",

		"pub mod Child;\n",
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Terminal/Child.rs",

		r#"fn Test() {
	let _ = PathTestOnly::X;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Test/Integration.rs",

		r#"fn T() {
	let _ = IntegrationOnly::X;
	let _ = DevUsed::X;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/tests/DefaultIntegration.rs",

		r#"fn T() {
	let _ = DefaultTestsOnly::X;
}
"#,
	);

	let Findings = Scan(&Fixture).expect("scan fixture");

	let Unused = Findings.Unused.join("\n");

	let Test_Only = Findings.Test_Only.join("\n");

	assert!(Unused.contains("UnusedNormal"), "{Unused}");

	for Normal in [
		"NormalModule",

		"FeatureModule",

		"DevUsed",

		"CfgDevUsed",

		"InlineDevUsed",
	] {
		assert!(!Unused.contains(Normal), "{Normal} in unused:\n{Unused}");

		assert!(
			!Test_Only.contains(Normal),

			"{Normal} in test-only:\n{Test_Only}"
		);
	}

	for Test_Only_Dependency in [
		"CfgModuleOnly",

		"PathTestOnly",

		"IntegrationOnly",

		"DefaultTestsOnly",

		"InlineTestOnly",
	] {
		assert!(
			Test_Only.contains(Test_Only_Dependency),

			"{Test_Only_Dependency} missing from test-only:\n{Test_Only}"
		);

		assert!(
			!Unused.contains(Test_Only_Dependency),

			"{Test_Only_Dependency} in unused:\n{Unused}"
		);
	}

	let _ = std::fs::remove_dir_all(&Fixture);
}

use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
