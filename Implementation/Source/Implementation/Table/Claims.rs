//! # Implementation::Table::Claims: Read the `Rows` const of `EffectClaims.rs` into `(Domain, Pattern, Kind)`.
//!
//! ## Contract
//!
//! - `Fn`: Read the `Rows` const of `EffectClaims.rs` into `(Domain, Pattern,
//!   Kind)`, from a literal tuple-array `Rows` const or from the compact
//!   `STRINGS` + `ROW_DOMAIN`/`ROW_METHOD`/`ROW_KIND` columns decoded by
//!   `Build_Rows`.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Table`; the parent module owns the shared
//!   contract.

/// Read the `Rows` const of `EffectClaims.rs` into `(Domain, Pattern, Kind)`.
pub fn Fn(
	Text:&str,

	Path:&str,
) -> Result<Vec<(String, String, String)>, String> {
	let File = syn::parse_file(Text).map_err(|Why| format!("{Path}: {Why}"))?;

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
		.ok_or_else(|| format!("{Path}: no `Rows` const"))?;

	let Array = match &*Constant.expr {
		syn::Expr::Reference(Each) => {
			match &*Each.expr {
				syn::Expr::Array(Array) => Some(Array),

				_ if Builds_Rows(&Each.expr) => None,

				_ => {
					return Err(format!(
						"{Path}: `Rows` is not an array reference"
					));
				},
			}
		},

		syn::Expr::Array(Array) => Some(Array),

		_ if Builds_Rows(&Constant.expr) => None,

		_ => return Err(format!("{Path}: `Rows` is not an array")),
	};

	if let Some(Array) = Array {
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

	let Compact_Error = || {
		format!(
			"{Path}: compact `STRINGS`/`ROW_DOMAIN`/`ROW_METHOD`/`ROW_KIND` tables are missing or malformed"
		)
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

	if Domains.len() != Methods.len() || Methods.len() != Kinds.len() {
		return Err(Compact_Error());
	}

	let mut Out:Vec<(String, String, String)> = Vec::with_capacity(Domains.len());

	for Index in 0..Domains.len() {
		let Domain = Strings
			.get(Domains[Index])
			.cloned()
			.ok_or_else(Compact_Error)?;

		let Pattern = Strings
			.get(Methods[Index])
			.cloned()
			.ok_or_else(Compact_Error)?;

		let Kind = Strings
			.get(Kinds[Index])
			.cloned()
			.ok_or_else(Compact_Error)?;

		Out.push((Domain, Pattern, Kind));
	}

	Ok(Out)
}

fn Builds_Rows(Expression:&syn::Expr) -> bool {
	match Expression {
		syn::Expr::Reference(Each) => Builds_Rows(&Each.expr),

		syn::Expr::Call(Each) => {
			match &*Each.func {
				syn::Expr::Path(Path) => Path.path.is_ident("Build_Rows"),

				_ => false,
			}
		},

		_ => false,
	}
}

fn Array_Items<'a>(File:&'a syn::File, Name:&str) -> Option<&'a syn::ExprArray> {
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

fn Strings_From(Array:&syn::ExprArray) -> Option<Vec<String>> {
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

fn Indices_From(Array:&syn::ExprArray) -> Option<Vec<usize>> {
	Array
		.elems
		.iter()
		.map(|Element| {
			match Element {
				syn::Expr::Lit(Literal) => {
					match &Literal.lit {
						syn::Lit::Int(Value) => Value.base10_parse::<usize>().ok(),

						_ => None,
					}
				},

				_ => None,
			}
		})
		.collect()
}
