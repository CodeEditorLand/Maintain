//! # ValidateModel::Parse::Rust::Const::Extract_Named_Const_Strings: leaf

/// Find a named constant array of strings anywhere in a Rust file.
pub fn Fn(
	Source: &str,

	Const_Name: &str,
) -> Result<Option<Vec<String>>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("{Const_Name}: {Error}"))?;

	if let Some(Texts) = Find_Mod_Const_Strings(&File.items, Const_Name) {
		return Ok(Some(Texts));
	}

	Ok(Find_Const_Strings_Recursive(&File.items, Const_Name))
}

use crate::Parse::Rust::Const::Find_Mod_Const_Strings::Fn as Find_Mod_Const_Strings;
use crate::Parse::Rust::Const::Find_Const_Strings_Recursive::Fn as Find_Const_Strings_Recursive;
