//! # Format::Rule::Keys::Collector::Scan_Object: Split one brace group's tokens into `key: value` entries.
//!
//! ## Contract
//!
//! - `Method`: Split one brace group's tokens into `key: value` entries.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Keys::Collector`; the parent module owns the
//!   shared contract.

impl<'a> KeysCollector<'a> {
	/// Split one brace group's tokens into `key: value` entries.
	pub(super) fn Scan_Object(&mut self, Tokens:&proc_macro2::TokenStream) {
		let mut Groups:Vec<Vec<TokenTree>> = vec![Vec::new()];

		for Tree in Tokens.clone() {
			match Tree {
				TokenTree::Punct(Each) if Each.as_char() == ',' => {
					Groups.push(Vec::new());
				},

				Other => {
					match Groups.last_mut() {
						Some(Each) => Each.push(Other),

						None => {},
					}
				},
			}
		}

		let mut Entries:Vec<Entry::KeysEntryRow> = Vec::new();

		for Each in Groups {
			match Each.is_empty() {
				true => continue,

				false => {},
			}

			let Key = match Each.first() {
				Some(TokenTree::Ident(Ident)) => Ident.to_string(),

				Some(TokenTree::Literal(Literal)) => {
					match Literal_Key::Fn(&Literal.to_string()) {
						Some(Key) => Key,

						None => return,
					}
				},

				_ => return,
			};

			match Each.get(1) {
				Some(TokenTree::Punct(Punct)) if Punct.as_char() == ':' => {},

				_ => return,
			}

			let First = match Each.first() {
				Some(TokenTree::Ident(Ident)) => Ident.span(),

				Some(TokenTree::Literal(Literal)) => Literal.span(),

				_ => return,
			};

			let Last = match Each.last() {
				Some(Tree) => Tree.span(),

				None => return,
			};

			match Eliminate::Transform::Locate::Span::Fn(
				match First.join(Last) {
					Some(Each) => Each,

					None => return,
				},
				self.Source,
			) {
				Some((Start, End)) => {
					Entries.push(Entry::KeysEntryRow {
						Comment:None,

						End,

						Key,

						Start,
					})
				},

				None => return,
			}
		}

		use proc_macro2::{TokenStream, TokenTree};

		match Entries.len() >= 2 {
			true => self.Containers.push(Container::Struct { Entries }),

			false => {},
		}
	}
}

use Style::Keys::{Collect::Literal_Key, Object_Literal::KeysObject_Literal, Entry::KeysEntryRow};

use super::KeysCollector;
