//! # ValidateModel::Parse::Rust::Const::Find_Const_Strings_Recursive: leaf

pub(in crate::Parse) fn Fn(
	Items: &[syn::Item],

	Const_Name: &str,
) -> Option<Vec<String>> {
	for Item in Items {
		match Item {
			syn::Item::Mod(Module) => {
				if let Some((_, Inner)) = &Module.content {
					if let Some(Texts) =
						Fn(Inner, Const_Name)
					{
						return Some(Texts);
					}
				}
			},

			syn::Item::Const(Value) => {
				if Value.ident == Const_Name {
					if let Some(Texts) = Str_Array(&Value.expr) {
						return Some(Texts);
					}
				}
			},

			_ => {},
		}
	}

	None
}

use crate::Parse::Rust::Expression::Str_Array::Fn as Str_Array;
