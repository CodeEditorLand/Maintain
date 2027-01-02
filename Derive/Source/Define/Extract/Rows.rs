//! # Derive::Define::Extract::Rows: Read the rows of the array the constant initialises.
//!
//! ## Contract
//!
//! - `Fn`: Read the rows of the array the constant initialises.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Define::Extract`; the parent module owns the shared
//!   contract.

/// Read the rows of the array the constant initialises.
pub fn Fn(
	Expression: &syn::Expr,

	Items: &[syn::Item],

	Path: &str,

	Root: &std::path::Path,
) -> Result<Vec<crate::Define::Project::Row::ProjectRowRow>, Vec<String>> {
	let Array = crate::Table::Array::Fn(Expression, Path)?;

	let mut Out: Vec<crate::Define::Project::Row::ProjectRowRow> = Vec::new();

	for Each in &Array.elems {
		let Fields = match Each {
			syn::Expr::Tuple(Value) => &Value.elems,

			_ => {
				return Err(vec![format!("{Path}: define row is not a tuple")]);
			},
		};

		let mut Texts: Vec<String> = Vec::new();

		for Field in Fields {
			match crate::Define::Extract::Resolve::Fn(Field, Items, Path, Root) {
				Ok(Some(Value)) => Texts.push(Value),

				Ok(None) => {
					return Err(vec![format!(
						"{Path}: define row has a non-string field"
					)]);
				},

				Err(Each) => {
					return Err(Each);
				},
			}
		}

		match Texts.as_slice() {
			[Define, Env, Default, Kind] => {
				Out.push(crate::Define::Project::Row::ProjectRowRow {
					Define: Define.clone(),

					Env: Env.clone(),

					Default: Default.clone(),

					Kind: Kind.clone(),
				})
			},

			_ => {
				return Err(vec![format!(
					"{Path}: define row does not have four fields"
				)]);
			},
		}
	}

	Ok(Out)
}

use crate::Define::Project::Row;
