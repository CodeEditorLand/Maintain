//! # ValidateModel::Parse::Rust::Fact::Extract_Fact_Table_Names: leaf

/// Derive the fact-table file names emitted by Rest's `FactTable/Tree.rs` by
/// reading its `Table!("<name>", …)` macro invocations as tokens.
pub fn Fn(Source: &str) -> Result<Vec<String>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("FactTable/Tree.rs: {Error}"))?;

	let mut Out: Vec<String> = Vec::new();

	// The `Table!` invocations live inside `pub fn Fn`, not at file top level:
	// walk the whole token tree so nested macro calls are found too.
	Collect_Table_Macro_Names(
		quote::ToTokens::to_token_stream(&File),
		&mut Out,
	);

	Out.sort();

	Out.dedup();

	Ok(Out)
}

use crate::Parse::Rust::Fact::Collect_Table_Macro_Names::Fn as Collect_Table_Macro_Names;
