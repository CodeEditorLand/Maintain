//! # Eliminate::Transform::Run: parse, eliminate, render
//!
//! ## What this is
//!
//! The reformatting path: parse the source, run the `VisitMut` eliminator to
//! a fixed point, and render the whole file through `prettyplease` when
//! anything moved.
//!
//! ## Why it exists
//!
//! `--Reformat` asks for a canonical file. `prettyplease` is the one renderer
//! that turns the mutated tree into stable text, and `Ok(None)` tells the
//! caller no binding was removed so a clean file is never rewritten.
//!
//! ## What it refuses
//!
//! - A silent reformat: `Ok(None)` means no binding was removed.
//! - An unbounded loop: the pass ceiling is `Fallback::Const`.
//! - A false change: the output is returned only when `Rewrite` reports a
//!   removal.

use crate::Eliminate::{
	Error,
	Fallback::Const as MaxIterations,
	Options,
	Result,
};
use super::Rewrite;

/// Inline single-use bindings and render the canonical file.
pub fn Fn(
	Source:&str,

	Options:&Options::Struct,
) -> Result::Type<Option<String>> {
	let mut AST:syn::File = syn::parse_str(Source).map_err(|Cause| {
		Error::Enum::Parse { Path:String::new(), Source:Cause }
	})?;

	let mut AnyChanged = false;

	for _ in 0..MaxIterations {
		match Rewrite::Fn(&mut AST, Options) {
			true => AnyChanged = true,

			false => break,
		}
	}

	match AnyChanged {
		true => Ok(Some(prettyplease::unparse(&AST))),

		false => Ok(None),
	}
}
