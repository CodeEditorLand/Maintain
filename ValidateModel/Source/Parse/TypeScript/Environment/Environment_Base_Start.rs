//! # ValidateModel::Parse::TypeScript::Environment::Environment_Base_Start: leaf

pub(in crate::Parse) fn Fn(Expr: &Expression<'_>) -> Option<usize> {
	match Expr {
		Expression::ParenthesizedExpression(Paren) => {
			Fn(&Paren.expression)
		},

		Expression::StaticMemberExpression(Member) => {
			if Member.property.name.as_str() == "env"
				&& matches!(&Member.object, Expression::ImportMeta(_))
			{
				Some(Member.span.start as usize)
			} else {
				None
			}
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Expression,
	StaticMemberExpression,
};
