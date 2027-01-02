//! # ValidateModel::Parse::TypeScript::Expression::Is_Ident: leaf

pub(in crate::Parse) fn Fn(Expr: &Expression<'_>, Name: &str) -> bool {
	matches!(Expr, Expression::Identifier(Ident) if Ident.name.as_str() == Name)
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Expression,
};
