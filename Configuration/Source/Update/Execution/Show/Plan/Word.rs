//! # Update::Execution::Show::Plan::Word: The word a plan prints for one ecosystem.

/// The word a plan prints for one ecosystem.
pub(crate) fn Fn(Kind: &Kind::ManifestKindEnum) -> &'static str {
	match Kind {
		Kind::ManifestKindEnum::Cargo => "cargo",

		Kind::ManifestKindEnum::NPM => "npm",

		Kind::ManifestKindEnum::Python => "python",
	}
}

use ::Manifest::Kind;
