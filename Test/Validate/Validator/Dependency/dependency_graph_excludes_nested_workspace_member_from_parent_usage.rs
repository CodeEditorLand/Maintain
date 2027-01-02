//! # Test::Validate::Validator::Dependency::dependency_graph_excludes_nested_workspace_member_from_parent_usage: Dependency graph excludes nested workspace member from parent usage.

/// Dependency graph excludes nested workspace member from parent usage.
#[test]
fn dependency_graph_excludes_nested_workspace_member_from_parent_usage() {

	use Check::Dependency_Graph::Scan;

	let Fixture = Scratch("dependency-graph-nested-member");

	Write_Fixture(
		&Fixture,

		"Cargo.toml",

		r#"[workspace]
members = ["Parent", "Parent/Leaf"]
[workspace.dependencies]
UsedInParent = { path = "Parent" }
LeafOnly = { path = "Parent/Leaf" }
LeafIntegrationOnly = { path = "Parent/Leaf" }
"#,
	);

	Write_Fixture(
		&Fixture,

		"Parent/Cargo.toml",

		r#"[package]
name = "Parent"
version = "0.0.0"
edition = "2021"

[lib]
path = "Configuration/Source/Library.rs"

[dependencies]
UsedInParent = { workspace = true }
LeafOnly = { workspace = true }
LeafIntegrationOnly = { workspace = true }
"#,
	);

	Write_Fixture(
		&Fixture,

		"Parent/Configuration/Source/Library.rs",

		r#"pub fn Use() {
	let _ = UsedInParent::X;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Parent/Leaf/Cargo.toml",

		r#"[package]
name = "Leaf"
version = "0.0.0"
edition = "2021"

[lib]
path = "Source/Library.rs"

[[test]]
name = "Integration"
path = "Test/Integration.rs"
"#,
	);

	Write_Fixture(
		&Fixture,

		"Parent/Leaf/Source/Library.rs",

		r#"pub fn Use() {
	let _ = LeafOnly::X;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Parent/Leaf/Test/Integration.rs",

		r#"fn T() {
	let _ = LeafIntegrationOnly::X;
}
"#,
	);

	let Findings = Scan(&Fixture).expect("scan fixture");

	assert_eq!(Findings.Members, 2);

	assert!(
		Findings.Unused.iter().any(|Each| Each.contains("LeafOnly")),

		"{:?}",

		Findings.Unused
	);

	assert!(
		Findings.Unused.iter().any(|Each| Each.contains("LeafIntegrationOnly")),

		"{:?}",

		Findings.Unused
	);

	assert!(
		!Findings.Unused.iter().any(|Each| Each.contains("UsedInParent")),

		"{:?}",

		Findings.Unused
	);

	assert!(
		!Findings
			.Test_Only
			.iter()
			.any(|Each| Each.contains("LeafIntegrationOnly")),

		"{:?}",

		Findings.Test_Only
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
