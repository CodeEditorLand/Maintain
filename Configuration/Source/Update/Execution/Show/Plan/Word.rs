//! # Update::Execution::Show::Plan::Word: The word a plan prints for one ecosystem.

/// The word a plan prints for one ecosystem.
pub(crate) fn Fn(Kind:&Kind::Enum) -> &'static str {

	match Kind {
		Kind::Enum::Cargo => "cargo",

		Kind::Enum::NPM => "npm",

		Kind::Enum::Python => "python",
	}
}

use crate::{
	Manifest::Kind,
	Update::Planning::Plan::{Model::Action, Struct},
};
