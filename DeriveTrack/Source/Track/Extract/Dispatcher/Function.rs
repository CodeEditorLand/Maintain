//! # DeriveTrack::Track::Extract::Dispatcher::Function: One named function in a file.
//!
//! ## Contract
//!
//! - `Fn`: one named function in a file.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTrack::Track::Extract::Dispatcher`; the parent module
//!   owns the shared contract.

/// One named function in a file.
pub fn Fn<'a>(Source: &'a File, Name: &str) -> Option<&'a syn::ItemFn> {
	for Each in &Source.items {
		match Each {
			Item::Fn(Value) => {
				match Value.sig.ident.to_string() == Name {
					true => return Some(Value),

					false => {},
				}
			},

			_ => {},
		}
	}

	None
}

use syn::{File, Item};
