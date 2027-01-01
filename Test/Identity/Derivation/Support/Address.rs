//! # Test::Identity::Derivation::Support::Address: The axes a name needs, as the standard spells them.

/// The axes a name needs, as the standard spells them.
pub(crate) fn Fn() -> Render::Address::RenderAddress {
	Render::Address::RenderAddress {
		ArtifactRole: "Executable".to_string(),

		Edition: "Native".to_string(),

		Evaluation: "Candidate".to_string(),

		Form: "CLI".to_string(),

		Target: "aarch64-apple-darwin".to_string(),
	}
}

use Identity::Render;
