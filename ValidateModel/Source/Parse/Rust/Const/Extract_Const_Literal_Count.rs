//! # ValidateModel::Parse::Rust::Const::Extract_Const_Literal_Count: leaf

/// Count the string literals of the first `const Const:&[&str] = &[ … ];`
/// array in a consumer file.
pub fn Fn(Source: &str) -> Result<usize, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("consumer: {Error}"))?;

	Ok(Find_Const_Literal_Count(&File.items).unwrap_or(0))
}

use crate::Parse::Rust::Const::Find_Const_Literal_Count::Fn as Find_Const_Literal_Count;
