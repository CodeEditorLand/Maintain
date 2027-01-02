//! # ValidateModel::Parse::Rust::Const::Find_Const_Literal_Count: leaf

pub(in crate::Parse) fn Fn(Items: &[syn::Item]) -> Option<usize> {
	for Item in Items {
		match Item {
			syn::Item::Mod(Module) => {
				if let Some((_, Inner)) = &Module.content {
					if let Some(Count) = Fn(Inner) {
						return Some(Count);
					}
				}
			},

			syn::Item::Const(Value) => {
				if Value.ident == "Const" {
					if let Some(Array) = Str_Array_Expr(&Value.expr) {
						return Some(
							Array
								.iter()
								.map(|Each| Count_String_Literals(Each))
								.sum(),
						);
					}
				}
			},

			_ => {},
		}
	}

	None
}

use crate::Parse::Rust::Expression::Count_String_Literals::Fn as Count_String_Literals;
use crate::Parse::Rust::Expression::Str_Array_Expr::Fn as Str_Array_Expr;
