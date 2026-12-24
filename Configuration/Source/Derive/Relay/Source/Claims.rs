//! # Derive::Relay::Source::Claims: Read every `(Domain, Pattern, Kind)` row of the `Rows` const.
//!
//! ## Contract
//!
//! - `Fn`: Read every `(Domain, Pattern, Kind)` row of the `Rows` const.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Source`; the parent module owns the shared contract.


/// Read every `(Domain, Pattern, Kind)` row of the `Rows` const.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, the `Rows` const is missing,
/// or a row is not a three-string tuple.
pub fn Fn(Text:&str, Path:&str) -> Result<Vec<Claim::Struct>, Vec<String>> {
	let File = syn::parse_file(Text)
		.map_err(|Cause| vec![format!("{Path}: {Cause}")])?;

	for Item in &File.items {
		let syn::Item::Const(Constant) = Item else {
			continue;
		};

		if Constant.ident != "Rows" {
			continue;
		}

		let Array = match &*Constant.expr {
			syn::Expr::Reference(Reference) => {
				match &*Reference.expr {
					syn::Expr::Array(Array) => Array,

					_ => {
						return Err(vec![format!(
							"{Path}: `Rows` is not an array reference"
						)]);
					},
				}
			},

			syn::Expr::Array(Array) => Array,

			_ => {
				return Err(vec![format!(
					"{Path}: `Rows` is not an array"
				)]);
			},
		};

		let mut Out:Vec<Claim::Struct> = Vec::new();

		for Element in &Array.elems {
			let syn::Expr::Tuple(Tuple) = Element else {
				return Err(vec![format!(
					"{Path}: a `Rows` element is not a tuple"
				)]);
			};

			let Parts:Vec<String> = Tuple
				.elems
				.iter()
				.map(|Part| {
					match Part {
						syn::Expr::Lit(Literal) => {
							match &Literal.lit {
								syn::Lit::Str(Text) => Some(Text.value()),

								_ => None,
							}
						},

						_ => None,
					}
				})
				.collect::<Option<Vec<String>>>()
				.ok_or_else(|| {
					vec![format!(
						"{Path}: a `Rows` tuple element is not a \
						 string literal"
					)]
				})?;

			if Parts.len() != 3 {
				return Err(vec![format!(
					"{Path}: a `Rows` tuple has {} elements",
					Parts.len()
				)]);
			}

			Out.push(Claim::Struct {
				Domain:Parts[0].clone(),

				Kind:Parts[2].clone(),

				Pattern:Parts[1].clone(),
			});
		}

		return Ok(Out);
	}

	Err(vec![format!("{Path}: no `Rows` const")])
}

use crate::Derive::Relay::Record::Claim;
