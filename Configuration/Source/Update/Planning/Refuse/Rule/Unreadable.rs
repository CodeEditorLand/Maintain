//! # Update::Planning::Refuse::Rule::Unreadable: The reason a manifest cannot be planned against at all.

/// The reason a manifest cannot be planned against at all.
pub(crate) fn Fn(Kind: &Kind::ManifestKindEnum) -> &'static str {
	match Kind {
		Kind::ManifestKindEnum::Cargo => "not readable as a Cargo manifest",

		Kind::ManifestKindEnum::NPM => "not parseable as JSON - ncu skipped",

		Kind::ManifestKindEnum::Python => "not readable as a Python manifest",
	}
}

use ::Manifest::Kind;
