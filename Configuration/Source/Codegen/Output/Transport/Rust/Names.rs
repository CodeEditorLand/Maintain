//! # Codegen::Output::Transport::Rust::Names: the `&[...]` literal of one name list
//!
//! ## Contract
//!
//! - `Fn(Names:&[String]) -> TokenStream`: the `&[...]` slice literal of one
//!   name list through `quote!`; an empty list is `&[]`.

/// The `&[...]` literal of one name list.
pub fn Fn(Names:&[String]) -> TokenStream {

	quote! { &[#(#Names),*] }
}

use proc_macro2::TokenStream;

use quote::quote;
