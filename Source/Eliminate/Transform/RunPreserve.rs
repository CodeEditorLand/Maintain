
//! # Eliminate::Transform::RunPreserve: preserve every untouched byte
//!
//! ## What this is
//!
//! The default path: repeat one preserve pass until it reports no change, or
//! until the pass ceiling is reached.
//!
//! ## Why it exists
//!
//! A source file is mostly text the AST does not model - comments, section
//! banners, alignment. Rewriting only the binding and its use site is what
//! makes the tool safe to run over a live tree, and a repeated pass is what
//! collapses a chain of bindings.
//!
//! ## What it refuses
//!
//! - A span API: this path needs no `proc_macro2` location data.
//! - An unbounded loop: the pass ceiling is `Fallback::Const`.
//! - A false change: `Ok(None)` means no binding was removed.

use crate::Eliminate::Fallback::Const as MaxIterations;
use crate::Eliminate::Result;

use super::PreservePass;

/// Inline single-use bindings without reformatting the file.
pub fn Fn(
	Source:&str,

	Options:&crate::Eliminate::Options::Struct,
) -> Result::Type<Option<String>> {
	let mut Working = Source.to_owned();

	let mut AnyChanged = false;

	for _ in 0..MaxIterations {
		match PreservePass::Fn(&Working, Options)? {
			Some(Next) => {
				Working = Next;

				AnyChanged = true;
			},

			None => break,
		}
	}

	match AnyChanged {
		true => Ok(Some(Working)),

		false => Ok(None),
	}
}
