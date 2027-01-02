//! # ValidateModel::Parse::Rust::Expression::Str_Array_Expr: leaf

pub(in crate::Parse) fn Fn(Expr: &syn::Expr) -> Option<Vec<&syn::Expr>> {
	let Array = match Unwrap_Reference(Expr) {
		syn::Expr::Array(Value) => Value,

		_ => return None,
	};

	Some(Array.elems.iter().collect())
}

use crate::Parse::Rust::Expression::Unwrap_Reference::Fn as Unwrap_Reference;
