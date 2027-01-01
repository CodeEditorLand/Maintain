//! # Derive::Relay::Source::Claims: Read every `(Domain, Pattern, Kind)` row of the `Rows` const.
//!
//! ## Contract
//!
//! - `Fn`: Read every `(Domain, Pattern, Kind)` row of the `Rows` const from
//!   the compact `STRINGS` pool + `ROW_DOMAIN`/`ROW_METHOD`/`ROW_KIND` columns
//!   or from a literal tuple-array `Rows` const.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Source`; the parent module owns the shared
//!   contract.

/// Read every `(Domain, Pattern, Kind)` row of the `Rows` const.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, the `Rows` const is missing, a
/// legacy row is not a three-string tuple, or the compact `STRINGS`/`ROW_*`
/// tables are missing, malformed or out of range.
pub fn Fn(
	Text: &str,

	Path: &str,
) -> Result<Vec<Claim::RecordClaim>, Vec<String>> {
	let File = syn::parse_file(Text)
		.map_err(|Cause| vec![format!("{Path}: {Cause}")])?;

	let Constant = File
		.items
		.iter()
		.find_map(|Item| {
			match Item {
				syn::Item::Const(Constant) if Constant.ident == "Rows" => {
					Some(Constant)
				},

				_ => None,
			}
		})
		.ok_or_else(|| vec![format!("{Path}: no `Rows` const")])?;

	let Legacy = match &*Constant.expr {
		syn::Expr::Reference(Reference) => {
			match &*Reference.expr {
				syn::Expr::Array(Array) => Some(Array),

				_ => None,
			}
		},

		syn::Expr::Array(Array) => Some(Array),

		_ => None,
	};

	if let Some(Array) = Legacy {
		let mut Out: Vec<Claim::RecordClaim> = Vec::new();

		for Element in &Array.elems {
			let syn::Expr::Tuple(Tuple) = Element else {
				return Err(vec![format!(
					"{Path}: a `Rows` element is not a tuple"
				)]);
			};

			let Parts: Vec<String> = Tuple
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

			Out.push(Claim::RecordClaim {
				Domain: Parts[0].clone(),

				Kind: Parts[2].clone(),

				Pattern: Parts[1].clone(),
			});
		}

		return Ok(Out);
	}

	let Compact_Error = || {
		vec![format!(
			"{Path}: compact `STRINGS`/`ROW_DOMAIN`/`ROW_METHOD`/`ROW_KIND` tables are missing or malformed"
		)]
	};

	let Strings = Array_Items(&File, "STRINGS")
		.and_then(Strings_From)
		.ok_or_else(Compact_Error)?;

	let Domains = Array_Items(&File, "ROW_DOMAIN")
		.and_then(Indices_From)
		.ok_or_else(Compact_Error)?;

	let Methods = Array_Items(&File, "ROW_METHOD")
		.and_then(Indices_From)
		.ok_or_else(Compact_Error)?;

	let Kinds = Array_Items(&File, "ROW_KIND")
		.and_then(Indices_From)
		.ok_or_else(Compact_Error)?;

	if Strings.is_empty()
		|| Domains.is_empty()
		|| Domains.len() != Methods.len()
		|| Methods.len() != Kinds.len()
	{
		return Err(Compact_Error());
	}

	let mut Out: Vec<Claim::RecordClaim> = Vec::with_capacity(Domains.len());

	for Index in 0..Domains.len() {
		let Domain =
			Strings.get(Domains[Index]).cloned().ok_or_else(Compact_Error)?;

		let Pattern =
			Strings.get(Methods[Index]).cloned().ok_or_else(Compact_Error)?;

		let Kind =
			Strings.get(Kinds[Index]).cloned().ok_or_else(Compact_Error)?;

		Out.push(Claim::RecordClaim { Domain, Kind, Pattern });
	}

	Ok(Out)
}

fn Array_Items<'a>(
	File: &'a syn::File,

	Name: &str,
) -> Option<&'a syn::ExprArray> {
	for Item in &File.items {
		let syn::Item::Const(Constant) = Item else {
			continue;
		};

		if Constant.ident != Name {
			continue;
		}

		return match &*Constant.expr {
			syn::Expr::Reference(Reference) => {
				match &*Reference.expr {
					syn::Expr::Array(Array) => Some(Array),

					_ => None,
				}
			},

			syn::Expr::Array(Array) => Some(Array),

			_ => None,
		};
	}

	None
}

fn Strings_From(Array: &syn::ExprArray) -> Option<Vec<String>> {
	Array
		.elems
		.iter()
		.map(|Element| {
			match Element {
				syn::Expr::Lit(Literal) => {
					match &Literal.lit {
						syn::Lit::Str(Text) => Some(Text.value()),

						_ => None,
					}
				},

				_ => None,
			}
		})
		.collect()
}

fn Indices_From(Array: &syn::ExprArray) -> Option<Vec<usize>> {
	Array
		.elems
		.iter()
		.map(|Element| {
			match Element {
				syn::Expr::Lit(Literal) => {
					match &Literal.lit {
						syn::Lit::Int(Value) => {
							Value.base10_parse::<usize>().ok()
						},

						_ => None,
					}
				},

				_ => None,
			}
		})
		.collect()
}

use crate::Relay::Record::Claim;
