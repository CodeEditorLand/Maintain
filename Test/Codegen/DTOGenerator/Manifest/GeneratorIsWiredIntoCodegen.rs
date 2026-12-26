//! # Test::Codegen::DTOGenerator::Manifest::GeneratorIsWiredIntoCodegen: The generator is registered in `Verb::Enum`, `All::Operations` and

/// The generator is registered in `Verb::Enum`, `All::Operations` and
/// `Run::Fn`.
#[test]
fn Fn() {

	let Source = crate::Support::RepoRoot::Fn()
		.join("Element/Maintain/Configuration/Source/Codegen");

	for (File, Needle) in [
		("Engine/Verb.rs", "DTO,"),

		("Engine/All/Operations.rs", "(\"DTO\", Verb::Enum::DTO)"),

		("Engine/Run.rs", "Verb::Enum::DTO => DTO::Fn::Fn(LandRoot, DryRun)"),
	] {
		assert!(
			std::fs::read_to_string(Source.join(File))
				.unwrap_or_else(|Cause| panic!("{File}: {Cause}"))
				.contains(Needle),

			"{File} does not wire DTO"
		);
	}
}

use std::path::PathBuf;

use LibraryMaintain::{Codegen, Derive};
