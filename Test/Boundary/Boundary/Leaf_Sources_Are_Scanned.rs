//! # Test::Boundary::Boundary::Leaf_Sources_Are_Scanned: Report scans every Maintain leaf crate source.

/// Report scans the leaf crate sources added by the compile-graph split
/// (`Compile`, `Grammar`, `Intake`, `Scenario`, `Format`, `Repository`, `Icon`,
/// `Oracle`, `Release`, `Query`) and refuses forbidden research references
/// found in them.
#[test]
fn Leaf_Sources_Are_Scanned() {

	let Root = crate::Support::Temp_Root::Fn("leaf-sources");

	let Maintain = Root.join("Element/Maintain");

	for Relative in [
		"Compile/Source",

		"Grammar/Source",

		"Intake/Configuration/Source",

		"Scenario/Source",

		"Format/Source",

		"Repository/Source",

		"Icon/Source",

		"Oracle/Source",

		"Release/Source",

		"Query/Source",

		"GeneratorRegistry/Source",
	] {
		std::fs::create_dir_all(Maintain.join(Relative))
			.expect("create leaf source");
	}

	std::fs::write(
		Maintain.join("Cargo.toml"),

		"[package]\nname = \"Maintain\"\nversion = \"0.0.1\"\n",
	)
	.expect("write Maintain Cargo.toml");

	for (Relative, Text) in [
		(
			"Compile/Source/Violation.rs",

			"pub const Violation:&str = \"Keys.json\";\n",
		),

		(
			"Grammar/Source/Violation.rs",

			"pub const Violation:&str = \"Research/Keys.rs\";\n",
		),

		(
			"Intake/Configuration/Source/Violation.rs",

			"pub const Violation:&str = \"Classification.json\";\n",
		),

		(
			"Scenario/Source/Violation.rs",

			"pub const Violation:&str = \"Keys.json\";\n",
		),

		(
			"Format/Source/Violation.rs",

			"pub const Violation:&str = \"Research/Keys.rs\";\n",
		),

		(
			"Repository/Source/Violation.rs",

			"pub const Violation:&str = \"Classification.json\";\n",
		),

		(
			"Icon/Source/Violation.rs",

			"pub const Violation:&str = \"Keys.json\";\n",
		),

		(
			"Oracle/Source/Violation.rs",

			"pub const Violation:&str = \"Research/Keys.rs\";\n",
		),

		(
			"Release/Source/Violation.rs",

			"pub const Violation:&str = \"Classification.json\";\n",
		),

		(
			"Query/Source/Violation.rs",

			"pub const Violation:&str = \"Keys.json\";\n",
		),

		(
			"GeneratorRegistry/Source/Violation.rs",

			"pub const Violation:&str = \"Research/Keys.rs\";\n",
		),
	] {
		std::fs::write(Maintain.join(Relative), Text)
			.expect("write leaf violation");
	}

	let Summary = Boundary::Report::Fn(&Root).expect("report");

	assert_eq!(Summary.Files_Scanned, 11, "{:?}", Summary.Forbidden_Refs);

	for Needle in [
		"Compile/Source/Violation.rs:1: Keys.json",

		"Grammar/Source/Violation.rs:1: Research/",

		"Intake/Configuration/Source/Violation.rs:1: Classification.json",

		"Scenario/Source/Violation.rs:1: Keys.json",

		"Format/Source/Violation.rs:1: Research/",

		"Repository/Source/Violation.rs:1: Classification.json",

		"Icon/Source/Violation.rs:1: Keys.json",

		"Oracle/Source/Violation.rs:1: Research/",

		"Release/Source/Violation.rs:1: Classification.json",

		"Query/Source/Violation.rs:1: Keys.json",

		"GeneratorRegistry/Source/Violation.rs:1: Research/",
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

use ::Boundary;
