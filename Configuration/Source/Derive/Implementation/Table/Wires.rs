//! # Derive::Implementation::Table::Wires: Read the string literals of one macro invocation, optionally filtered by
//!
//! ## Contract
//!
//! - `Fn`: Read the string literals of one macro invocation, optionally filtered by
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Table`; the parent module owns the shared contract.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Derive::Fn::Fn;

/// Read the string literals of one macro invocation, optionally filtered by
/// prefix.
pub(crate) fn Fn(
	Text:&str,

	Path:&str,

	Macro:&str,

	Prefix:Option<&str>,
) -> Result<Vec<String>, String> {
	let File = syn::parse_file(Text).map_err(|Why| format!("{Path}: {Why}"))?;

	for Item in &File.items {
		let syn::Item::Macro(Each) = Item else {
			continue;
		};

		if Each.ident.is_some() {
			continue;
		}

		let Last = Each
			.mac
			.path
			.segments
			.last()
			.map(|Segment| Segment.ident == Macro)
			.unwrap_or(false);

		if !Last {
			continue;
		}

		let mut Out:Vec<String> = Vec::new();

		for Tree in Each.mac.tokens.clone() {
			let proc_macro2::TokenTree::Literal(Value) = Tree else {
				continue;
			};

			let Ok(syn::Lit::Str(Str)) =
				syn::parse2::<syn::Lit>(proc_macro2::TokenStream::from(
					proc_macro2::TokenTree::Literal(Value),
				))
			else {
				continue;
			};

			let Value = Str.value();

			match Prefix {
				Some(Prefix) if !Value.starts_with(Prefix) => continue,

				_ => Out.push(Value),
			}
		}

		return Ok(Out);
	}

	Err(format!("{Path}: no `{Macro}!` invocation"))
}
