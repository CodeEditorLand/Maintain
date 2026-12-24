//! # Codegen::Output::Transport::Rust::Wires: the `vec![...]` literal of one wire list
//!
//! ## Contract
//!
//! - `Fn(Wires:&[Wire]) -> TokenStream`: the `vec![...]` literal of one wire
//!   list through `quote!`; an empty list is `Vec::new()`.

/// The `vec![...]` literal of one wire list.
pub fn Fn(Wires:&[Wire]) -> TokenStream {
	if Wires.is_empty() {
		return quote! { Vec::new() };
	}

	let Variants:Vec<Ident> = Wires
		.iter()
		.map(|Each| format_ident!("{}", Each.AsStr()))
		.collect();

	quote! { vec![#(Common::Transport::Manifest::Entry::Wire::#Variants),*] }
}

use Common::Transport::Manifest::Entry::Wire;
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
