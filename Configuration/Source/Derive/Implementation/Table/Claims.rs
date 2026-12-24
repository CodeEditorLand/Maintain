//! # Derive::Implementation::Table::Claims: Read the `Rows` const of `EffectClaims.rs` into `(Domain, Pattern, Kind)`.
//!
//! ## Contract
//!
//! - `Fn`: Read the `Rows` const of `EffectClaims.rs` into `(Domain, Pattern, Kind)`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Table`; the parent module owns the shared contract.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Derive::Fn::Fn;

/// Read the `Rows` const of `EffectClaims.rs` into `(Domain, Pattern, Kind)`.
pub(crate) fn Fn(
	Text:&str,

	Path:&str,
) -> Result<Vec<(String, String, String)>, String> {
	let File = syn::parse_file(Text).map_err(|Why| format!("{Path}: {Why}"))?;

	for Item in &File.items {
		let syn::Item::Const(Constant) = Item else {
			continue;
		};

		if Constant.ident != "Rows" {
			continue;
		}

		let Array = match &*Constant.expr {
			syn::Expr::Reference(Each) => {
				match &*Each.expr {
					syn::Expr::Array(Array) => Array,

					_ => {
						return Err(format!(
							"{Path}: `Rows` is not an array reference"
						));
					},
				}
			},

			syn::Expr::Array(Array) => Array,

			_ => return Err(format!("{Path}: `Rows` is not an array")),
		};

		let mut Out:Vec<(String, String, String)> = Vec::new();

		for Element in &Array.elems {
			let syn::Expr::Tuple(Tuple) = Element else {
				return Err(format!("{Path}: a `Rows` element is not a tuple"));
			};

			let mut Parts:Vec<String> = Vec::new();

			for Part in &Tuple.elems {
				match Part {
					syn::Expr::Lit(Literal) => {
						match &Literal.lit {
							syn::Lit::Str(Value) => Parts.push(Value.value()),

							_ => {
								return Err(format!(
									"{Path}: a `Rows` tuple element is not a \
								 string literal"
								));
							},
						}
					},

					_ => {
						return Err(format!(
							"{Path}: a `Rows` tuple element is not a string \
							 literal"
						));
					},
				}
			}

			if Parts.len() != 3 {
				return Err(format!(
					"{Path}: a `Rows` tuple has {} elements",
					Parts.len()
				));
			}

			Out.push((Parts[0].clone(), Parts[1].clone(), Parts[2].clone()));
		}

		return Ok(Out);
	}

	Err(format!("{Path}: no `Rows` const"))
}
