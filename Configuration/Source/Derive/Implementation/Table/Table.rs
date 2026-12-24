//! # Derive::Implementation::Table::Table: Read a `const <Name>: &[Struct]` table into named string cells.
//!
//! ## Contract
//!
//! - `Fn`: Read a `const <Name>: &[Struct]` table into named string cells.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Table`; the parent module owns the shared contract.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Record::State::Row::Struct as Row;

use crate::Derive::Implementation::Derive::Fn::Fn;

/// Read a `const <Name>: &[Struct]` table into named string cells.
pub(crate) fn Fn(
	Text:&str,

	Path:&str,

	Name:&str,
) -> Result<Vec<BTreeMap<String, String>>, String> {
	let File = syn::parse_file(Text).map_err(|Why| format!("{Path}: {Why}"))?;

	for Item in &File.items {
		let syn::Item::Const(Constant) = Item else {
			continue;
		};

		if Constant.ident != Name {
			continue;
		}

		let Expr = match &*Constant.expr {
			syn::Expr::Reference(Each) => &*Each.expr,

			Each => Each,
		};

		let syn::Expr::Array(Array) = Expr else {
			return Err(format!("{Path}: `{Name}` is not an array"));
		};

		let mut Out:Vec<BTreeMap<String, String>> = Vec::new();

		for Element in &Array.elems {
			let syn::Expr::Struct(Struct) = Element else {
				continue;
			};

			let mut Row:BTreeMap<String, String> = BTreeMap::new();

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

	Err(format!("{Path}: no `{Name}` const"))
}
