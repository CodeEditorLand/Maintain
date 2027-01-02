//! # ValidateModel::Parse::Rust::Const::Find_Mod_Const_Strings: leaf

pub(in crate::Parse) fn Fn(
	Items: &[syn::Item],

	Const_Name: &str,
) -> Option<Vec<String>> {
	for Item in Items {
		if let syn::Item::Const(Value) = Item {
			if Value.ident == Const_Name {
				if let Some(Texts) = Str_Array(&Value.expr) {
					return Some(Texts);
				}
			}
		}
	}

	None
}

use crate::Parse::Rust::Expression::Str_Array::Fn as Str_Array;
