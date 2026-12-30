//! # Update::Planning::Refuse::Rule::Permits: Whether the policy lets a pass move `Name` in this ecosystem.

/// Whether the policy lets a pass move `Name` in this ecosystem.
pub(crate) fn Fn(
	Resolved:&crate::Policy::Struct,

	Kind:&Kind::Enum,

	Name:&str,
) -> bool {
	let (Allow, Reject) = match Kind {
		Kind::Enum::Cargo => (&Resolved.Cargo.Allow, &Resolved.Cargo.Reject),

		Kind::Enum::NPM => (&Resolved.NPM.Allow, &Resolved.NPM.Reject),

		Kind::Enum::Python => (&Resolved.Python.Allow, &Resolved.Python.Reject),
	};

	Allow.iter().any(|Each| Each.as_str() == Name)
		|| !Reject.iter().any(|Each| Each.as_str() == Name)
}

use ::Manifest::{Kind, Struct};
use crate::{
	Update::Planning::Plan::Model::Refusal,
};
