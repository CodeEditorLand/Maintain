
//! # Eliminate::Transform::PreservePass: one binding, one pass
//!
//! ## What this is
//!
//! Parse the working text, walk its items, and return the first text edit
//! that removes an eligible binding.
//!
//! ## Why it exists
//!
//! One edit per pass is what keeps the byte offsets honest: the text is
//! re-parsed before the next binding is located, so a stale offset cannot
//! corrupt the file.
//!
//! ## What it refuses
//!
//! - A batched edit: offsets are recomputed by re-parsing.
//! - A guessed path: a parse failure carries no file name here; the caller
//!   stamps it.
//! - A silent change: `None` means no binding was eligible.

use crate::Eliminate::{Error, Result};

use super::TryItemPreserve;

/// Apply one binding's text edit, or report that none was eligible.
pub fn Fn(
	Working:&str,

	Options:&crate::Eliminate::Options::Struct,
) -> Result::Type<Option<String>> {
	let AST:syn::File = syn::parse_str(Working)
		.map_err(|Cause| Error::Enum::Parse {
			Path:String::new(),

			Source:Cause,
		})?;

	for Item in &AST.items {
		let Found = TryItemPreserve::Fn(Item, Working, Options)?;

		match Found {
			Some(Next) => return Ok(Some(Next)),

			None => {}
		}
	}

	Ok(None)
}
