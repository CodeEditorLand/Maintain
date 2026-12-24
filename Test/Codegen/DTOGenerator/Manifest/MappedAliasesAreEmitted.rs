//! # Test::Codegen::DTOGenerator::Manifest::MappedAliasesAreEmitted: Every Mapped row appears as a Rust alias in its family's Mountain output.

use std::path::PathBuf;

use LibraryMaintain::{Codegen, Derive};

/// Every Mapped row appears as a Rust alias in its family's Mountain output.
#[test]
fn Fn() {
	let Root = crate::Support::RepoRoot::Fn();

	let Project =
		Derive::DTO::Derive::Surface::Fn::Fn(&Root).expect("derived DTO project");

	let Manifest = &Project.Classification;

	assert_eq!(Manifest.Mapped.len(), 22, "Mapped DTO rows");

	for Row in &Manifest.Mapped {
		let Parts:Vec<&str> = Row.Common.split("::").collect();

		assert!(
			Parts.len() >= 3 && Parts[1] == "DTO",
			"mapped Common target shape: {}",
			Row.Common
		);

		let Family = Project
			.Families
			.iter()
			.find(|Each| Each.Name == Parts[0])
			.unwrap_or_else(|| {
				panic!("mapped Common family missing: {}", Row.Common)
			});

		let Output =
			std::fs::read_to_string(Root.join(&Family.Outputs.Mountain))
				.unwrap_or_else(|Cause| {
					panic!("{}: {Cause}", Family.Outputs.Mountain)
				});

		let Alias = format!(
			"pub type {} = Common::{}::DTO::{};",
			Row.Struct,
			Parts[0],
			Parts[2..].join("::")
		);

		assert!(
			Output.contains(&Alias),
			"{} is missing alias `{Alias}`",
			Family.Outputs.Mountain
		);
	}
}
