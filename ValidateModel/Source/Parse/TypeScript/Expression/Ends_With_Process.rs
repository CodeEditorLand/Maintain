//! # ValidateModel::Parse::TypeScript::Expression::Ends_With_Process: leaf

pub(in crate::Parse) fn Fn(Expr: &Expression<'_>) -> bool {
	match Expr {
		Expression::Identifier(Ident) => Ident.name.as_str() == "process",

		Expression::StaticMemberExpression(Member) => {
			Member.property.name.as_str() == "process"
		},

		Expression::ComputedMemberExpression(Member) => {
			matches!(&Member.expression, Expression::StringLiteral(Text) if Text.value.as_str() == Some("process"))
		},

		Expression::ParenthesizedExpression(Paren) => {
			Fn(&Paren.expression)
		},

		_ => false,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	ComputedMemberExpression,
	Expression,
	StaticMemberExpression,
};
