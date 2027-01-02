//! # ValidateModel::Parse::TypeScript::Expression::Is_JSON_Stringify: leaf

pub(in crate::Parse) fn Fn(Expr: &Expression<'_>, Name: &str) -> bool {
	match Expr {
		Expression::CallExpression(Call) => {
			Is_Member(&Call.callee, "JSON", "stringify")
				&& matches!(Call.arguments.first(), Some(Argument::Identifier(Ident)) if Ident.name.as_str() == Name)
		},

		_ => false,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Argument,
	CallExpression,
	Expression,
};

use crate::Parse::TypeScript::Expression::Is_Member::Fn as Is_Member;
