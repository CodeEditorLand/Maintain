//! # Test::Codegen::DTOGenerator::TypeScript::NoHandBuiltTypeScriptText: The DTO generator builds typed TypeScript declarations, not text.

/// The DTO generator builds typed TypeScript declarations, not text.
#[test]
fn Fn() {
	let Root = crate::Support::RepoRoot::Fn();

	let Source = Root.join(
		"Element/Maintain/Configuration/Source/Codegen/Generator/DTO/RenderTs.rs",
	);

	let Text = std::fs::read_to_string(&Source)
		.unwrap_or_else(|Cause| panic!("{}: {Cause}", Source.display()));

	for Pattern in ["format!(", ".push_str(", ".replace(", ".find("] {
		assert!(
			!Text.contains(Pattern),
			"Codegen/Generator/DTO/RenderTs.rs still contains splice pattern `{Pattern}`"
		);
	}

	for Needle in
		["Section::Type(", "Section::Import(", "Type_Decl", "Type_Member"]
	{
		assert!(
			Text.contains(Needle),
			"Codegen/Generator/DTO/RenderTs.rs does not use typed `{Needle}`"
		);
	}

	assert!(
		!LibraryMaintain::Registry::Splice_Allow()
			.iter()
			.any(|Each| {
				*Each
					== "Element/Maintain/Configuration/Source/Codegen/Generator/DTO/RenderTs.rs"
			}),
		"Codegen/Generator/DTO/RenderTs.rs must not remain in SpliceAllow"
	);
}

use std::path::PathBuf;

use LibraryMaintain::{Codegen, Derive};
