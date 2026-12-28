//! # Derive::Table::Row: one string-tuple row of a constant table read as data.
//!
//! ## Contract
//!
//! - `Fn(Expression, Path, Kind, Arity) -> Result<Vec<Vec<String>>,
//!   Vec<String>>`: unwrap the constant initialiser's array and read every
//!   tuple row's string fields, refusing a non-tuple row, a non-string field
//!   and a row of the wrong arity with `Err(Vec<String>)` prefixed with `Path`
//!   (mechanism: `Derive::Table::Array` and `Derive::Table::Str`).
//! - `MUST` keep the row order of the array and each row's field order
//!   (mechanism: `Vec`).
//! - `MUST` name the row kind (`alias`, `tier`, `swallow`, `stub`) in the
//!   refusal text so each extractor keeps its own error wording.
//!
//! ## Limits
//!
//! - Reads only a tuple of string literals; a row built from a named constant
//!   or a macro is refused rather than guessed.
//! - Does not map the fields to a record; the owning extractor constructs its
//!   own row type from the returned field strings.
//!
//! Because: the alias, tier, swallow and stub tables are all arrays of
//! string-tuple rows, so one reader owns the tuple/arity refusals instead of
//! four copies.

/// Read the string-tuple rows of one constant initialiser.
///
/// # Errors
///
/// Returns `Err` naming `Path` when the initialiser is not an array, a row is
/// not a tuple, a field is not a string literal, or a row has the wrong arity.
pub(crate) fn Fn(
	Expression:&syn::Expr,

	Path:&str,

	Kind:&str,

	Arity:usize,
) -> Result<Vec<Vec<String>>, Vec<String>> {

	let Array = crate::Derive::Table::Array::Fn(Expression, Path)?;

	let mut Out:Vec<Vec<String>> = Vec::new();

	for Each in &Array.elems {
		let Fields = match Each {
			syn::Expr::Tuple(Value) => &Value.elems,

			_ => {
				return Err(vec![format!("{Path}: {Kind} row is not a tuple")]);
			},
		};

		let mut Texts:Vec<String> = Vec::new();

		for Field in Fields {
			match crate::Derive::Table::Str::Fn(Field) {
				Some(Value) => Texts.push(Value),

				None => {
					return Err(vec![format!(
						"{Path}: {Kind} row has a non-string field"
					)]);
				},
			}
		}

		if Texts.len() != Arity {
			let Count = match Arity {
				2 => "two",

				3 => "three",

				_ => "the expected number of",
			};

			return Err(vec![format!(
				"{Path}: {Kind} row does not have {Count} fields"
			)]);
		}

		Out.push(Texts);
	}

	Ok(Out)
}
