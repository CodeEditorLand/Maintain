//! # Update::Execution::Show::Plan::Word: The word a plan prints for one ecosystem.

/// The word a plan prints for one ecosystem.
pub(crate) fn Fn(Kind:&Kind::Enum) -> &'static str {
	match Kind {
		Kind::Enum::Cargo => "cargo",

		Kind::Enum::NPM => "npm",

		Kind::Enum::Python => "python",
	}
}

use ::Manifest::Kind;
use crate::{
	Update::Planning::Plan::{Model::Action, Struct},
};
