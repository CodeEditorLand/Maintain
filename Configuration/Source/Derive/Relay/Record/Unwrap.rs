//! # Derive::Relay::Record::Unwrap: Strip the wrappers a TypeScript initializer carries.
//!
//! ## Contract
//!
//! - `Fn`: Strip the wrappers a TypeScript initializer carries.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record`; the parent module owns the shared
//!   contract.

/// Strip the wrappers a TypeScript initializer carries.
///
/// `satisfies`, `as` and parentheses are transparent for finding the object
/// or array literal an initializer holds.
pub(crate) fn Fn<'a>(Value:&'a ast::Expression<'a>) -> &'a ast::Expression<'a> {

	match Value {
		ast::Expression::TSSatisfiesExpression(Each) => Fn(&Each.expression),

		ast::Expression::TSAsExpression(Each) => Fn(&Each.expression),

		ast::Expression::ParenthesizedExpression(Each) => Fn(&Each.expression),

		_ => Value,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;
