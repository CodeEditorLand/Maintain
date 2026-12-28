//! # Derive::Registration::Extract::Call::Callee: The name a callee expression denotes.
//!
//! ## Contract
//!
//! - `Fn`: the name a callee expression denotes.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Registration::Extract::Call`; the parent module owns
//!   the shared contract.

/// The name a callee expression denotes.
pub(crate) fn Fn<'a>(Value:&'a ast::Expression<'a>) -> Option<&'a str> {

	match Value {
		ast::Expression::Identifier(Each) => Some(Each.name.as_str()),

		ast::Expression::StaticMemberExpression(Each) => {
			Some(Each.property.name.as_str())
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;
