//! # ValidateModel::Parse::Rust::Const::Find_Module_Const_Strings: leaf

pub(in crate::Parse) fn Fn(
	Items: &[syn::Item],

	Module_Name: &str,

	Const_Name: &str,
) -> Option<Vec<String>> {
	for Item in Items {
		if let syn::Item::Mod(Module) = Item {
			if Module.ident == Module_Name {
				if let Some((_, Inner)) = &Module.content {
					return Find_Mod_Const_Strings(Inner, Const_Name);
				}
			}
		}
	}

	None
}

use crate::Parse::Rust::Const::Find_Mod_Const_Strings::Fn as Find_Mod_Const_Strings;
