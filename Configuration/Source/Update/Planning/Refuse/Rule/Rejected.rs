//! # Update::Planning::Refuse::Rule::Rejected: The policy list that refuses a name in this ecosystem.

/// The policy list that refuses a name in this ecosystem.
pub(crate) fn Fn(Kind: &Kind::ManifestKindEnum) -> &'static str {
	match Kind {
		Kind::ManifestKindEnum::Cargo => "Policy.cargo.reject",

		Kind::ManifestKindEnum::NPM => "Policy.npm.reject",

		Kind::ManifestKindEnum::Python => "Policy.python.reject",
	}
}

use ::Manifest::Kind;
