//! # Derive::Command::Extract::Ident: The identifier an expression is, when it is a bare one.
//!
//! ## Contract
//!
//! - `Fn`: The identifier an expression is, when it is a bare one.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Command::Extract`; the parent module owns the shared
//!   contract.

/// The identifier an expression is, when it is a bare one.
pub(crate) fn Fn(Expression:&ast::Expression<'_>) -> Option<String> {

	match Expression {
		ast::Expression::Identifier(Value) => {
			Some(Value.name.as_str().to_string())
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Derive::Command::Extract::Value::Fn as Value;
