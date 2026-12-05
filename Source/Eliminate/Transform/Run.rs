
//! # Eliminate::Transform::Run: parse, eliminate, splice
//!
//! ## What this is
//!
//! The reformatting path: parse the source, run up to the pass ceiling of
//! `VisitMut` eliminations, then rebuild the text by splicing only the
//! ranges that changed. When span data is unavailable the whole file is
//! unparsed through `prettyplease`.
//!
//! ## Why it exists
//!
//! Splicing keeps the comments, blank lines and indentation the AST does not
//! carry, and the `prettyplease` fallback is the only correct answer when
//! the compiler was built without span locations.
//!
//! ## What it refuses
//!
//! - A silent reformat: the fallback is the last resort, not the default.
//! - An unbounded loop: the pass ceiling is `Fallback::Const`.
//! - A false change: `Ok(None)` means no binding was removed.

use crate::Eliminate::Fallback::Const as MaxIterations;
use crate::Eliminate::{Error, Result};

use super::{Inline, TryPatchSource};

/// Inline single-use bindings and splice the changed ranges.
pub fn Fn(
	Source:&str,

	Options:&crate::Eliminate::Options::Struct,
) -> Result::Type<Option<String>> {
	let mut AST:syn::File = syn::parse_str(Source)
		.map_err(|Cause| Error::Enum::Parse {
			Path:String::new(),

			Source:Cause,
		})?;

	let mut AnyChanged = false;

	for _ in 0..MaxIterations {
		let mut Eliminator = Inline::Eliminator::Struct::New(Options);

		syn::visit_mut::visit_file_mut(&mut Eliminator, &mut AST);

		match Eliminator.Changed {
			true => AnyChanged = true,

			false => break,
		}
	}

	match AnyChanged {
		true => {}

		false => return Ok(None),
	}

	match TryPatchSource::Fn(Source, &AST) {
		Some(Patched) => return Ok(Some(Patched)),

		None => {}
	}

	Ok(Some(prettyplease::unparse(&AST)))
}
