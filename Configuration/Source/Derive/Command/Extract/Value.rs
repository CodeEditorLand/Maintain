//! # Derive::Command::Extract::Value: The string literal an expression is, when it is one.
//!
//! ## Contract
//!
//! - `Fn`: The string literal an expression is, when it is one.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Command::Extract`; the parent module owns the shared
//!   contract.

/// The string literal an expression is, when it is one.
pub(crate) fn Fn<'a>(Expression:&'a ast::Expression<'a>) -> Option<&'a str> {

	match Expression {
		ast::Expression::StringLiteral(Value) => Value.value.as_str(),

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;
