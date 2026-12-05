//! # Eliminate::Transform::TryPatchSource: splice the changed ranges
//!
//! ## What this is
//!
//! Re-parse the original source, pair its items with the mutated ones, and
//! splice only the statements that disappeared.
//!
//! ## Why it exists
//!
//! The mutated AST carries no usable positions, so the original text is
//! parsed a second time and the two are compared statement by statement.
//! Every failure returns `None`, which is what selects the `prettyplease`
//! fallback instead of writing a half-spliced file.
//!
//! ## What it refuses
//!
//! - A partial splice: any unresolved range falls back to a full unparse.
//! - An empty patch list: nothing changed, so nothing is written.
//! - An unsorted patch list: patches are ordered by start offset first.

use super::{CollectBlockPatches, Patch};

/// Splice the changed ranges, or report that the fallback must run.
pub fn Fn(Source:&str, MutatedAST:&syn::File) -> Option<String> {
	let OriginalAST:syn::File = syn::parse_str(Source).ok()?;

	let mut Patches:Vec<Patch::Struct> = Vec::new();

	for (OrigItem, MutItem) in
		OriginalAST.items.iter().zip(MutatedAST.items.iter())
	{
		match (OrigItem, MutItem) {
			(syn::Item::Fn(OrigFn), syn::Item::Fn(MutFn)) => {
				CollectBlockPatches::Fn(
					&OrigFn.block,
					&MutFn.block,
					Source,
					&mut Patches,
				)?;
			},

			_ => {},
		}
	}

	match Patches.is_empty() {
		true => return None,

		false => {},
	}

	Patches.sort_by_key(|Patch| Patch.Start);

	Patch::Apply::Fn(Source, &Patches)
}
