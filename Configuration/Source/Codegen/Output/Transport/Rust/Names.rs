//! # Codegen::Output::Transport::Rust::Names: the `String::from("...")` list of one name list
//!
//! ## Contract
//!
//! - `Fn(Names:&[String]) -> TokenStream`: the comma-separated
//!   `String::from("...")` list of one name list through `quote!`.

/// The `String::from("...")` list of one name list.
pub fn Fn(Names:&[String]) -> TokenStream {

	quote! { #(String::from(#Names)),* }
}

use proc_macro2::TokenStream;

use quote::quote;
