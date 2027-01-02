//! # ValidateModel::Parse::Rust::Const::Extract_String_Array: leaf

/// Parse one `pub mod Name { pub const Const:&[&str] = &[ … ]; }` table.
pub fn Fn(
	Source: &str,

	Module_Name: &str,
) -> Result<Option<Vec<String>>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("{Module_Name}: {Error}"))?;

	Ok(Find_Module_Const_Strings(&File.items, Module_Name, "Const"))
}

use crate::Parse::Rust::Const::Find_Module_Const_Strings::Fn as Find_Module_Const_Strings;
