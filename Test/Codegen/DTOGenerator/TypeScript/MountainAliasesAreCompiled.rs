//! # Test::Codegen::DTOGenerator::TypeScript::MountainAliasesAreCompiled: Every generated Mountain DTO family is declared from the crate root.

/// Every generated Mountain DTO family is declared from the crate root.
#[test]
fn MountainAliasesAreCompiled() {

	let Root = crate::Support::RepoRoot::Fn();

	let Library = std::fs::read_to_string(
		Root.join("Element/Mountain/Configuration/Source/Library.rs"),
	)
	.expect("Mountain Library.rs");

	assert!(
		Library.contains("pub mod Generated_DTO"),

		"Mountain Library.rs does not declare Generated_DTO"
	);

	let Manifest = DeriveDTO::DTO::Derive::Read::Read_Families::Fn(&Root)
		.expect("Common DTO manifest");

	for Family in &Manifest.Families {
		assert!(
			Library.contains(&format!(
				"#[path = \"../../Generated/DTO/{}.rs\"]",

				Family.Name
			)),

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
