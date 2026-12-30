//! # Test::Boundary::Boundary::Boundary_Own_Rules_And_Product_Keys_Modules_Are_Allowed: Maintain's own Boundary rule files and product Keys.rs/policy paths are not forbidden references while research references stay refused.

/// Maintain's own `Boundary` rule files, product `Keys.rs` modules, generated
/// `Fact/Keys.rs` paths and `*Policy.json` names are not forbidden references;
/// a real `Research/Keys.rs` reference is still refused.
#[test]
fn Fn() {
	let Root = crate::Support::Temp_Root::Fn("boundary-self-scan");

	let Maintain = Root.join("Element/Maintain");

	for Relative in [
		"Configuration/Source/Boundary/Contract",
		"Configuration/Source/Console/Dispatch/Key",
		"Derive/Source/FactKeys",
		"Generator/Source",
		"GeneratorRegistry/Source",
		"Codegen/Source/Generator",
	] {
		std::fs::create_dir_all(Maintain.join(Relative))
			.expect("create source");
	}

	std::fs::write(
		Maintain.join("Cargo.toml"),
		"[package]\nname = \"Maintain\"\nversion = \"0.0.1\"\n",
	)
	.expect("write Maintain Cargo.toml");

	for (Relative, Text) in [
		(
			"Configuration/Source/Boundary/Contract/ForbiddenTokens.rs",
			"pub const Const:[&str; 2] = [\"Keys.json\", \"Research/\"];\n",
		),
		(
			"Configuration/Source/Console/Dispatch/Key/Keys.rs",
			"pub const Keys:&str = \"local\";\n",
		),
		(
			"Configuration/Source/Console/Dispatch/Key/Lookup.rs",
			"#[path = \"Keys.rs\"]\npub mod Keys;\n",
		),
		(
			"Derive/Source/FactKeys/Constants.rs",
			"pub const KeysRust:&str = \"Element/Mountain/Configuration/Generated/Fact/Keys.rs\";\n",
		),
		(
			"GeneratorRegistry/Source/Library.rs",
			"pub const Output:&str = \"Element/Mountain/Configuration/Generated/Fact/Keys.rs\";\n",
		),
		(
			"Codegen/Source/Generator/SkyBridgeAdapters.rs",
			"pub const Policy:&str = \"Element/Maintain/Configuration/Codegen/SkyBridgeAdaptersPolicy.json\";\n",
		),
	] {
		std::fs::write(Maintain.join(Relative), Text).expect("write source");
	}

	let Summary = Boundary::Report::Fn(&Root).expect("report");

	assert!(Summary.Forbidden_Refs.is_empty(), "{:?}", Summary.Forbidden_Refs);

	assert!(Summary.Facades.is_empty(), "{:?}", Summary.Facades);

	assert!(Summary.Passed(), "{}", Summary.Detail());

	std::fs::write(
		Maintain.join("Configuration/Source/Console/Dispatch/Key/Research.rs"),
		"pub const Research_Keys:&str = \"Research/Keys.rs\";\n",
	)
	.expect("write research reference");

	let Refused = Boundary::Report::Fn(&Root).expect("report");

	assert_eq!(Refused.Forbidden_Refs.len(), 1, "{:?}", Refused.Forbidden_Refs);

	assert!(
		Refused.Forbidden_Refs[0]
			.replace('\\', "/")
			.contains("Research.rs:1: Research/"),
		"{:?}",
		Refused.Forbidden_Refs
	);

	assert!(!Refused.Passed(), "{}", Refused.Detail());

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;
