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
pub(crate) fn Fn(
	Expression:&syn::Expr,

	Path:&str,
) -> Result<Vec<crate::Derive::Define::Project::Row::Struct>, Vec<String>> {

	let Array = crate::Derive::Table::Array::Fn(Expression, Path)?;

	let mut Out:Vec<crate::Derive::Define::Project::Row::Struct> = Vec::new();

	for Each in &Array.elems {
		let Fields = match Each {
			syn::Expr::Tuple(Value) => &Value.elems,

			_ => {
				return Err(vec![format!("{Path}: define row is not a tuple")]);
			},
		};

		let mut Texts:Vec<String> = Vec::new();

		for Field in Fields {
			match crate::Derive::Table::Str::Fn(Field) {
				Some(Value) => Texts.push(Value),

				None => {
					return Err(vec![format!(
						"{Path}: define row has a non-string field"
					)]);
				},
			}
		}

		match Texts.as_slice() {
			[Define, Env, Default, Kind] => {
				Out.push(crate::Derive::Define::Project::Row::Struct {
					Define:Define.clone(),

					Env:Env.clone(),

					Default:Default.clone(),

					Kind:Kind.clone(),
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

use crate::Derive::Define::Project::Row;
