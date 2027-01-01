//! # DeriveTransport::Transport::Extract::Source::Table: Read a `const <Name>: &[Struct]` table into named string cells.
//!
//! ## Contract
//!
//! - `Fn`: read a `const <Name>: &[Struct]` table into named string cells.
//! - A literal table is an array of struct literals with string fields.
//! - A compact table is a `STRINGS` pool const, a `COLUMNS` const of `(field,
//!   column)` pairs whose columns are `&[u16]` indices into `STRINGS`, and a
//!   `COUNT` usize const; every row is decoded from the pool.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Extract::Source`; the parent
//!   module owns the shared contract.

/// Read a `const <Name>: &[Struct]` table into named string cells.
pub fn Fn(
	Text: &str,

	Path: &str,

	Name: &str,
) -> Result<Vec<BBTreeMap<String, String>>, String> {
	let File = syn::parse_file(Text).map_err(|Why| format!("{Path}: {Why}"))?;

	let mut Constants: BBTreeMap<String, &syn::Expr> = BBTreeMap::new();

	for Item in &File.items {
		if let syn::Item::Const(Constant) = Item {
			Constants.insert(Constant.ident.to_string(), &*Constant.expr);
		}
	}

	let Some(Expr) = Constants.get(Name).copied() else {
		return Err(format!("{Path}: no `{Name}` const"));
	};

	let Expr = Unwrap_Reference(Expr);

	if let syn::Expr::Array(Array) = Expr {
		let mut Out: Vec<BBTreeMap<String, String>> = Vec::new();

		for Element in &Array.elems {
			let syn::Expr::Struct(Struct) = Element else {
				continue;
			};

			let mut Row: BBTreeMap<String, String> = BBTreeMap::new();

			for Field in &Struct.fields {
				let Key = match &Field.member {
					syn::Member::Named(Ident) => Ident.to_string(),

					syn::Member::Unnamed(Index) => Index.index.to_string(),
				};

				if let syn::Expr::Lit(Literal) = &Field.expr {
					if let syn::Lit::Str(Value) = &Literal.lit {
						Row.insert(Key, Value.value());
					}
				}
			}

			Out.push(Row);
		}

		return Ok(Out);
	}

	let Strings = String_Array(
		Constants.get("STRINGS").copied().ok_or_else(|| {
			format!("{Path}: compact `{Name}` has no STRINGS const")
		})?,
		Path,
	)?;

	let Count = Unsigned_Const(
		Constants.get("COUNT").copied().ok_or_else(|| {
			format!("{Path}: compact `{Name}` has no COUNT const")
		})?,
		Path,
	)?;

	let Columns = Column_List(
		Constants.get("COLUMNS").copied().ok_or_else(|| {
			format!("{Path}: compact `{Name}` has no COLUMNS const")
		})?,
		&Constants,
		Path,
	)?;

	let mut Out: Vec<BBTreeMap<String, String>> = Vec::with_capacity(Count);

	for Index in 0..Count {
		let mut Row: BBTreeMap<String, String> = BBTreeMap::new();

		for (Field, Column) in &Columns {
			let At = *Column.get(Index).ok_or_else(|| {
				format!("{Path}: column `{Field}` is shorter than COUNT")
			})? as usize;

			let Value = Strings.get(At).ok_or_else(|| {
				format!(
					"{Path}: column `{Field}` index {At} is outside STRINGS"
				)
			})?;

			Row.insert(Field.clone(), Value.clone());
		}

		Out.push(Row);
	}

	Ok(Out)
}

fn Unwrap_Reference(Expr: &syn::Expr) -> &syn::Expr {
	match Expr {
		syn::Expr::Reference(Each) => &*Each.expr,

		Each => Each,
	}
}

fn String_Array(Expr: &syn::Expr, Path: &str) -> Result<Vec<String>, String> {
	let syn::Expr::Array(Array) = Unwrap_Reference(Expr) else {
		return Err(format!("{Path}: STRINGS is not an array"));
	};

	let mut Out: Vec<String> = Vec::new();

	for Element in &Array.elems {
		let syn::Expr::Lit(Literal) = Element else {
			return Err(format!("{Path}: STRINGS holds a non-literal"));
		};

		let syn::Lit::Str(Value) = &Literal.lit else {
			return Err(format!("{Path}: STRINGS holds a non-string"));
		};

		Out.push(Value.value());
	}

	Ok(Out)
}

fn Unsigned_Const(Expr: &syn::Expr, Path: &str) -> Result<usize, String> {
	let syn::Expr::Lit(Literal) = Unwrap_Reference(Expr) else {
		return Err(format!("{Path}: COUNT is not an integer literal"));
	};

	let syn::Lit::Int(Value) = &Literal.lit else {
		return Err(format!("{Path}: COUNT is not an integer literal"));
	};

	Value
		.base10_parse::<usize>()
		.map_err(|Why| format!("{Path}: COUNT is not a usize: {Why}"))
}

fn Column_List(
	Expr: &syn::Expr,

	Constants: &BBTreeMap<String, &syn::Expr>,

	Path: &str,
) -> Result<Vec<(String, Vec<u16>)>, String> {
	let syn::Expr::Array(Array) = Unwrap_Reference(Expr) else {
		return Err(format!("{Path}: COLUMNS is not an array"));
	};

	let mut Out: Vec<(String, Vec<u16>)> = Vec::new();

	for Element in &Array.elems {
		let syn::Expr::Tuple(Tuple) = Element else {
			return Err(format!("{Path}: a COLUMNS element is not a tuple"));
		};

		let mut Parts = Tuple.elems.iter();

		let Some(syn::Expr::Lit(Literal)) = Parts.next() else {
			return Err(format!(
				"{Path}: a COLUMNS field name is not a literal"
			));
		};

		let syn::Lit::Str(Field) = &Literal.lit else {
			return Err(format!(
				"{Path}: a COLUMNS field name is not a string"
			));
		};

		let Some(syn::Expr::Path(Column_Path)) = Parts.next() else {
			return Err(format!(
				"{Path}: a COLUMNS column is not a const path"
			));
		};

		let Some(Column_Ident) = Column_Path.path.get_ident() else {
			return Err(format!(
				"{Path}: a COLUMNS column is not a plain ident"
			));
		};

		let Column_Expr = Constants
			.get(&Column_Ident.to_string())
			.copied()
			.ok_or_else(|| {
				format!(
					"{Path}: COLUMNS column `{Column_Ident}` is not a const"
				)
			})?;

		let syn::Expr::Array(Column) = Unwrap_Reference(Column_Expr) else {
			return Err(format!(
				"{Path}: COLUMNS column `{Column_Ident}` is not an array"
			));
		};

		let mut Values: Vec<u16> = Vec::new();

		for Cell in &Column.elems {
			let syn::Expr::Lit(Literal) = Cell else {
				return Err(format!(
					"{Path}: COLUMNS column `{Column_Ident}` holds a non-literal"
				));
			};

			let syn::Lit::Int(Value) = &Literal.lit else {
				return Err(format!(
					"{Path}: COLUMNS column `{Column_Ident}` holds a non-integer"
				));
			};

			Values.push(Value.base10_parse::<u16>().map_err(|Why| {
				format!(
					"{Path}: COLUMNS column `{Column_Ident}` index is not a u16: {Why}"
				)
			})?);
		}

		Out.push((Field.value(), Values));
	}

	Ok(Out)
}

use bbtree::unsync::BBTreeMap;
