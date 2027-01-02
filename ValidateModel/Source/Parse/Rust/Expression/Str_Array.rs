//! # ValidateModel::Parse::Rust::Expression::Str_Array: leaf

pub(in crate::Parse) fn Fn(Expr: &syn::Expr) -> Option<Vec<String>> {
	let Array = match Unwrap_Reference(Expr) {
		syn::Expr::Array(Value) => Value,

		_ => return None,
	};

	let mut Out: Vec<String> = Vec::new();

	for Each in &Array.elems {
		Out.push(Str_Lit(Each)?);
	}

	Some(Out)
}

use crate::Parse::Rust::Expression::Str_Lit::Fn as Str_Lit;
use crate::Parse::Rust::Expression::Unwrap_Reference::Fn as Unwrap_Reference;
