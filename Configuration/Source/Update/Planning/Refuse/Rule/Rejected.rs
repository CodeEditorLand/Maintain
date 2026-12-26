//! # Update::Planning::Refuse::Rule::Rejected: The policy list that refuses a name in this ecosystem.

/// The policy list that refuses a name in this ecosystem.
pub(crate) fn Fn(Kind:&Kind::Enum) -> &'static str {

	match Kind {
		Kind::Enum::Cargo => "Policy.cargo.reject",

		Kind::Enum::NPM => "Policy.npm.reject",

		Kind::Enum::Python => "Policy.python.reject",
	}
}

use crate::{
	Manifest::{Kind, Struct},
	Update::Planning::Plan::Model::Refusal,
};
