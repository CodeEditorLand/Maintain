//! # ValidateModel::Parse::TypeScript::Expression::Is_Member: leaf

pub(in crate::Parse) fn Fn(Expr: &Expression<'_>, Object: &str, Property: &str) -> bool {
	match Expr {
		Expression::StaticMemberExpression(Member) => {
			Is_Ident(&Member.object, Object)
				&& Member.property.name.as_str() == Property
		},

		_ => false,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Expression,
	StaticMemberExpression,
};

use crate::Parse::TypeScript::Expression::Is_Ident::Fn as Is_Ident;
