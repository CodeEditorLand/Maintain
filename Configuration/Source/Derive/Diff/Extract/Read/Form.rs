//! # Derive::Diff::Extract::Read::Form: The form of the producing expression.
//!
//! ## Contract
//!
//! - `Fn`: The form of the producing expression.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Diff::Extract::Read`; the parent module owns the
//!   shared contract.

/// The form of the producing expression.
pub(crate) fn Fn(Value:&ast::Expression<'_>) -> String {

	match Value {
		ast::Expression::ArrowFunctionExpression(_) => "Arrow".to_string(),

		ast::Expression::CallExpression(_) => "Call".to_string(),

		ast::Expression::NewExpression(_) => "New".to_string(),

		_ => "Other".to_string(),
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;
