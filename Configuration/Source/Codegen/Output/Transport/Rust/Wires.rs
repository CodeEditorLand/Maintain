//! # Codegen::Output::Transport::Rust::Wires: the `&[...]` literal of one wire list
//!
//! ## Contract
//!
//! - `Fn(Wires:&[Wire]) -> TokenStream`: the `&[...]` slice literal of one wire
//!   list through `quote!`; an empty list is `&[]`.

/// The `&[...]` literal of one wire list.
pub fn Fn(Wires:&[Wire]) -> TokenStream {

	let Variants:Vec<Ident> =
		Wires.iter().map(|Each| format_ident!("{}", Each.Rust())).collect();

	quote! { &[#(Wire::#Variants),*] }
}

use Common::Transport::Manifest::Entry::Wire;

use proc_macro2::{Ident, TokenStream};

use quote::{format_ident, quote};
