//! # Contract::Tests::Support::Primitive: one primitive type expression

/// One primitive type expression.
pub(crate) fn Fn(Name: &str) -> Type_Expr {
	Type_Expr::Primitive(Name.to_string())
}

use crate::Contract::Model::Type_Expr;
