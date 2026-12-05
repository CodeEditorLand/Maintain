//! # Eliminate::Transform::TryItemPreserve: one item's blocks
//!
//! ## What this is
//!
//! Walk the blocks an item owns - the body of a free function, or the bodies
//! of the methods in an inherent impl - and try each one.
//!
//! ## Why it exists
//!
//! The preserve path edits text, so it needs a block whose statements can be
//! located in the original source. A free function and an impl method are
//! the two places a `let` binding lives at item level.
//!
//! ## What it refuses
//!
//! - A trait impl: its items are not edited by this path.
//! - A guess: an item with no body is `Ok(None)`, not an error.
//! - A partial walk: every method body is tried in order.

use crate::Eliminate::Result;
use super::TryBlockPreserve;

/// Try every block the item owns, in order.
pub fn Fn(
	Item:&syn::Item,

	Working:&str,

	Options:&crate::Eliminate::Options::Struct,
) -> Result::Type<Option<String>> {
	match Item {
		syn::Item::Fn(Found) => {
			TryBlockPreserve::Fn(&Found.block, Working, Options)
		},

		syn::Item::Impl(Impl) => {
			for ImplItem in &Impl.items {
				match ImplItem {
					syn::ImplItem::Fn(Method) => {
						let Next = TryBlockPreserve::Fn(
							&Method.block,
							Working,
							Options,
						)?;

						match Next {
							Some(Edited) => return Ok(Some(Edited)),

							None => {},
						}
					},

					_ => {},
				}
			}

			Ok(None)
		},

		_ => Ok(None),
	}
}
