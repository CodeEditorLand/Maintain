//! # Test::Boundary::Boundary::Maintain_Boundary_Passes: The Maintain boundary gate passes on the current tree.

/// The Maintain boundary gate passes on the current tree.
#[test]
fn Fn() {
	let Root = crate::Support::Land_Root::Fn();

	let Detail = Boundary::Check::Fn(&Root).expect("boundary gate");

	assert!(Detail.contains("plane Maintenance owner Maintain"), "{Detail}");

	assert!(Detail.contains("forbidden refs 0 files 0 deps 0"), "{Detail}");

	assert!(Detail.contains("facades 0"), "{Detail}");

	let Manifest =
		std::fs::read_to_string(Root.join("Element/Maintain/Cargo.toml"))
			.expect("read Maintain manifest");

	assert!(
		Manifest.contains("Compile = { workspace = true }"),
		"the active Compile leaf dependency must stay declared"
	);

	assert!(
		Manifest.contains("Oracle = { workspace = true }"),
		"the active Oracle leaf dependency must stay declared"
	);

	assert!(
		Manifest.contains("GeneratorRegistry = { workspace = true }"),
		"the active GeneratorRegistry leaf dependency must stay declared"
	);

	assert!(
		Manifest.contains("Boundary = { workspace = true }"),
		"the active Boundary leaf dependency must stay declared"
	);

	assert!(
		Manifest.contains("StateAuthority = { workspace = true }"),
		"the active StateAuthority leaf dependency must stay declared"
	);

	assert!(
		Boundary::Manifest::Deps_Of::Fn(&Manifest).is_empty(),
		"Maintain manifest must declare no forbidden dependency"
	);
}

use std::path::{Path, PathBuf};

use ::Boundary;
