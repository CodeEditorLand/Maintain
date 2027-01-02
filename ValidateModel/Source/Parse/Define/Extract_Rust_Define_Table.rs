//! # ValidateModel::Parse::Define::Extract_Rust_Define_Table: leaf

/// Read `Build::Define::Table` rows from Common's `Table.rs` through the
/// existing `Derive::Define::Extract` syn extractor, resolving named constants
/// under `Root`.
pub fn Fn(
	Source: &str,

	Path: &str,

	Root: &std::path::Path,
) -> Result<Vec<Define_Row>, String> {
	let Rows = ::Derive::Define::Extract::Fn::Fn(Source, Path, Root)
		.map_err(|Each| Each.join("; "))?;

	Ok(Rows
		.into_iter()
		.map(|Each| {
			Define_Row {
				Define: Each.Define,
				Environment: Each.Env,
				Default: Each.Default,
				Kind: Each.Kind,
			}
		})
		.collect())
}

use crate::Parse::Define::Define_Row::Struct as Define_Row;
