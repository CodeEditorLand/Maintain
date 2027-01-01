//! # Update::Planning::Refuse::Rule::Permits: Whether the policy lets a pass move `Name` in this ecosystem.

/// Whether the policy lets a pass move `Name` in this ecosystem.
pub(crate) fn Fn(
	Resolved: &crate::Policy::MaintainPolicy,

	Kind: &Kind::ManifestKindEnum,

	Name: &str,
) -> bool {
	let (Allow, Reject) = match Kind {
		Kind::ManifestKindEnum::Cargo => {
			(&Resolved.Cargo.Allow, &Resolved.Cargo.Reject)
		},

		Kind::ManifestKindEnum::NPM => {
			(&Resolved.NPM.Allow, &Resolved.NPM.Reject)
		},

		Kind::ManifestKindEnum::Python => {
			(&Resolved.Python.Allow, &Resolved.Python.Reject)
		},
	};

	Allow.iter().any(|Each| Each.as_str() == Name)
		|| !Reject.iter().any(|Each| Each.as_str() == Name)
}

use ::Manifest::{Kind, ManifestManifest};
