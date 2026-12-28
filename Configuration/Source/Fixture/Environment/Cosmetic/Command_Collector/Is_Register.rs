//! # Fixture::Environment::Cosmetic::Command_Collector::Is_Register: Whether a callee is `registerCommand` (bare or member).
//!
//! ## Contract
//!
//! - `Method`: Whether a callee is `registerCommand` (bare or member).
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Cosmetic::Command_Collector`; the
//!   parent module owns the shared contract.

impl<'a> Struct<'a> {

	/// Whether a callee is `registerCommand` (bare or member).
	pub(super) fn Is_Register(&self, Callee:&Expression<'a>) -> bool {
		match Callee {
			Expression::Identifier(One) => One.name == "registerCommand",

			Expression::StaticMemberExpression(One) => {
				One.property.name == "registerCommand"
			},

			_ => false,
		}
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Argument,
	BindingPattern,
	CallExpression,
	Expression,
	NewExpression,
	ObjectProperty,
	PropertyDefinition,
	PropertyKey,
	VariableDeclarator,
};

use super::Struct;
