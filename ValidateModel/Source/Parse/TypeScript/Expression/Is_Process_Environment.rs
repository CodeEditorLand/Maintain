//! # ValidateModel::Parse::TypeScript::Expression::Is_Process_Environment: leaf

pub(in crate::Parse) fn Fn(Expr: &Expression<'_>) -> bool {
	match Expr {
		Expression::StaticMemberExpression(Member) => {
			Member.property.name.as_str() == "env"
				&& Ends_With_Process(&Member.object)
		},

		Expression::ParenthesizedExpression(Paren) => {
			Fn(&Paren.expression)
		},

		_ => false,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Expression,
	StaticMemberExpression,
};

use crate::Parse::TypeScript::Expression::Ends_With_Process::Fn as Ends_With_Process;
