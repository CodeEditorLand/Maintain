//! # Update::Planning::Refuse::Rule::Unreadable: The reason a manifest cannot be planned against at all.

/// The reason a manifest cannot be planned against at all.
pub(crate) fn Fn(Kind:&Kind::Enum) -> &'static str {
	match Kind {
		Kind::Enum::Cargo => "not readable as a Cargo manifest",

		Kind::Enum::NPM => "not parseable as JSON - ncu skipped",

		Kind::Enum::Python => "not readable as a Python manifest",
	}
}

use ::Manifest::{Kind, Struct};
use crate::{
	Update::Planning::Plan::Model::Refusal,
};
