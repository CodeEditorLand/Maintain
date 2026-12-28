//! # Derive::Registration::Extract::Call::Member: The object an expression is a member of, when it is one.
//!
//! ## Contract
//!
//! - `Fn`: the object an expression is a member of, when it is one.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Registration::Extract::Call`; the parent module owns
//!   the shared contract.

/// The object an expression is a member of, when it is one.
pub(crate) fn Fn<'a>(Value:&'a ast::Expression<'a>) -> Option<&'a str> {

	match Value {
		ast::Expression::StaticMemberExpression(Each) => {
			match &Each.object {
				ast::Expression::Identifier(Object) => {
					Some(Object.name.as_str())
				},

				_ => None,
			}
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;
