//! # Test::Boundary::Boundary::Leaf_Sources_Are_Scanned: Report scans the Compile, Grammar and Intake leaf crate sources.

/// Report scans the `Compile`, `Grammar` and `Intake` leaf crate sources and
/// refuses forbidden research references found in them.
#[test]
fn Fn() {
	let Root = crate::Support::Temp_Root::Fn("leaf-sources");

	let Maintain = Root.join("Element/Maintain");

	for Relative in [
		"Compile/Source",
		"Grammar/Source",
		"Intake/Configuration/Source",
	] {
		std::fs::create_dir_all(Maintain.join(Relative)).expect("create leaf source");
	}

	std::fs::write(
		Maintain.join("Cargo.toml"),
		"[package]\nname = \"Maintain\"\nversion = \"0.0.1\"\n"
	)
	.expect("write Maintain Cargo.toml");

	for (Relative, Text) in [
		("Compile/Source/Violation.rs", "pub const Violation:&str = \"Keys.json\";\n"),
		("Grammar/Source/Violation.rs", "pub const Violation:&str = \"Research/Keys.rs\";\n"),
		(
			"Intake/Configuration/Source/Violation.rs",
			"pub const Violation:&str = \"Classification.json\";\n",
		),
	] {
		std::fs::write(Maintain.join(Relative), Text).expect("write leaf violation");
	}

	let Summary = Boundary::Report::Fn(&Root).expect("report");

	assert_eq!(Summary.Files_Scanned, 3, "{:?}", Summary.Forbidden_Refs);

	for Needle in [
		"Compile/Source/Violation.rs:1: Keys.json",
		"Grammar/Source/Violation.rs:1: Research/",
		"Intake/Configuration/Source/Violation.rs:1: Classification.json",
	] {
		assert!(
			Summary
				.Forbidden_Refs
				.iter()
				.any(|Each| Each.replace('\\', "/").ends_with(Needle)),
			"missing {Needle}: {:?}",
			Summary.Forbidden_Refs
		);
	}

	assert!(!Summary.Passed(), "{}", Summary.Detail());

	let Error = Boundary::Check::Fn(&Root).expect_err("gate must refuse");

	assert!(Error.contains("forbidden refs"), "{Error}");

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;
