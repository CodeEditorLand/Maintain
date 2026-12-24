//! # Test::Codegen::DTOGenerator::TypeScript::MountainAliasesAreCompiled: Every generated Mountain DTO family is declared from the crate root.

/// Every generated Mountain DTO family is declared from the crate root.
#[test]
fn Fn() {
	let Root = crate::Support::RepoRoot::Fn();

	let Library = std::fs::read_to_string(
		Root.join("Element/Mountain/Configuration/Source/Library.rs"),
	)
	.expect("Mountain Library.rs");

	assert!(
		Library.contains("pub mod Generated_DTO"),
		"Mountain Library.rs does not declare Generated_DTO"
	);

	let Manifest =
		Derive::DTO::Derive::Read::Read_Families::Fn(&Root)
			.expect("Common DTO manifest");

	for Family in &Manifest.Families {
		let Declaration =
			format!("#[path = \"../../Generated/DTO/{}.rs\"]", Family.Name);

		assert!(
			Library.contains(&Declaration),
			"Mountain Library.rs does not include {}",
			Family.Name
		);

		assert!(
			Root.join(&Family.Outputs.Mountain).is_file(),
			"{} is missing",
			Family.Outputs.Mountain
		);
	}
}

use std::path::PathBuf;

use LibraryMaintain::{Codegen, Derive};
