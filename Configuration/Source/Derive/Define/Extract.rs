//! # Derive::Define::Extract: the build-time define table read as data
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str) -> Result<Vec<Row::Struct>, Vec<String>>`:
//!   parses the Rust source and returns the `(Define, Env, Default, Kind)` rows
//!   of the top-level `Table` constant, in declaration order.
//! - `MUST` read the rows from the constant's initialiser, never from a regex
//!   over the file text (mechanism: `syn::parse_file` and a typed
//!   `syn::Expr::Array` walk).
//! - Refuses a source that does not parse, a missing `Table` constant, a
//!   non-string field and a row that does not have four fields with
//!   `Err(Vec<String>)` prefixed with `Path` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reads only a top-level `const Table` whose initialiser is an array (or a
//!   reference to one) of four-element string tuples.
//! - Does not evaluate any other constant expression; a row built from a named
//!   constant is refused rather than guessed.
//!
//! Cohesive mechanism: `Fn`, `Rows` and `Str` are one extraction pass over the
//! constant initialiser.

use super::Project::Row;

/// Read the define table from one Rust module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, the `Table` constant is absent or
/// its initialiser is not a string tuple array.
pub fn Fn(Text:&str, Path:&str) -> Result<Vec<Row::Struct>, Vec<String>> {

	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	for Item in &Source.items {
		match Item {
			syn::Item::Const(Value) => {
				match Value.ident == "Table" {
					true => return Rows(&Value.expr, Path),

					false => {},
				}
			},

			_ => {},
		}
	}

	Err(vec![format!("{Path}: no `Table` constant")])
}

/// Read the rows of the array the constant initialises.
fn Rows(
	Expression:&syn::Expr,

	Path:&str,
) -> Result<Vec<Row::Struct>, Vec<String>> {

	let Array = crate::Derive::Table::Array::Fn(Expression, Path)?;

	let mut Out:Vec<Row::Struct> = Vec::new();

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
				Out.push(Row::Struct {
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
