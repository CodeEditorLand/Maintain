//! # Derive::Stub::Extract::Rows: Read the rows of the array the constant initialises.
//!
//! ## Contract
//!
//! - `Fn`: Read the rows of the array the constant initialises.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Stub::Extract`; the parent module owns the shared
//!   contract.

/// Read the rows of the array the constant initialises.
pub(crate) fn Fn(
	Expression:&syn::Expr,

	Path:&str,
) -> Result<Vec<Row::Struct>, Vec<String>> {

	let Rows = crate::Derive::Table::Row::Fn(Expression, Path, "stub", 2)?;

	let mut Out:Vec<Row::Struct> = Vec::new();

	for Texts in Rows {
		let [Channel, Methods] = Texts.as_slice() else {
			return Err(vec![format!(
				"{Path}: stub row does not have two fields"
			)]);
		};

		Out.push(Row::Struct {
			Channel:Channel.clone(),

			Methods:Methods.clone(),
		});
	}

	Ok(Out)
}

use crate::Derive::Stub::Project::Row;
