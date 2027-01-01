//! # Format::Rule::Keys::Collector::Scan_Tokens: Walk a token stream for brace groups that hold `key: value` entries.
//!
//! ## Contract
//!
//! - `Method`: Walk a token stream for brace groups that hold `key: value`
//!   entries.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Keys::Collector`; the parent module owns the
//!   shared contract.

impl<'a> KeysCollector<'a> {
	/// Walk a token stream for brace groups that hold `key: value` entries.
	pub(super) fn Scan_Tokens(&mut self, Tokens: &proc_macro2::TokenStream) {
		use proc_macro2::{Delimiter, TokenTree};

		for Tree in Tokens.clone() {
			match Tree {
				TokenTree::Group(Group) => {
					match Group.delimiter() {
						Delimiter::Brace => self.Scan_Object(&Group.stream()),

						_ => {},
					}

					self.Scan_Tokens(&Group.stream());
				},

				_ => {},
			}
		}
	}
}

use super::KeysCollector;
