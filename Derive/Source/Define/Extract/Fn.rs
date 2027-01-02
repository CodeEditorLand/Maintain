//! # Derive::Define::Extract::Fn: Read the define table from one Rust module.
//!
//! ## Contract
//!
//! - `Fn`: Read the define table from one Rust module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Define::Extract`; the parent module owns the shared
//!   contract.

/// Read the define table from one Rust module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, the `Const` constant is absent or
/// its initialiser is not a string tuple array, or a named constant field cannot
/// be resolved under `Root`.
pub fn Fn(
	Text: &str,

	Path: &str,

	Root: &std::path::Path,
) -> Result<Vec<crate::Define::Project::Row::ProjectRowRow>, Vec<String>> {
	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	for Item in &Source.items {
		match Item {
			syn::Item::Const(Value) => {
			match Value.ident == "Const" {
				true => return Rows(&Value.expr, &Source.items, Path, Root),

					false => {},
				}
			},

			_ => {},
		}
	}

	Err(vec![format!("{Path}: no `Const` constant")])
}

use crate::Define::{Extract::Rows::Fn as Rows, Project::Row};
