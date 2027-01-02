//! # ValidateModel::Parse::TypeScript::Expression::Is_Environment_Owner: leaf

/// Whether `Expr` is a call to the shared `ReadEnvironment()` owner.
pub(in crate::Parse) fn Fn(Expr: &Expression<'_>) -> bool {
	match Expr {
		Expression::CallExpression(Call) => {
			Is_Ident(&Call.callee, "ReadEnvironment")
				&& Call.arguments.is_empty()
		},

		Expression::ParenthesizedExpression(Paren) => {
			Fn(&Paren.expression)
		},

		_ => false,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	CallExpression,
	Expression,
};

use crate::Parse::TypeScript::Expression::Is_Ident::Fn as Is_Ident;
