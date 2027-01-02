//! # ValidateModel::Parse::Rust::Expression::Unwrap_Reference: leaf

pub(in crate::Parse) fn Fn<'a>(Expr: &'a syn::Expr) -> &'a syn::Expr {
	match Expr {
		syn::Expr::Reference(Value) => Fn(&Value.expr),

		_ => Expr,
	}
}
