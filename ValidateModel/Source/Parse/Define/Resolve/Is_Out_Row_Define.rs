//! # ValidateModel::Parse::Define::Resolve::Is_Out_Row_Define: leaf

pub(in crate::Parse) fn Fn(Expr: &Expression<'_>) -> bool {
	match Expr {
		Expression::StaticMemberExpression(Member) => {
			Is_Ident(&Member.object, "Row")
				&& Member.property.name.as_str() == "Define"
		},

		_ => false,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Expression,
	StaticMemberExpression,
};

use crate::Parse::TypeScript::Expression::Is_Ident::Fn as Is_Ident;
