//! # Codegen::Output::Transport::Rust::Classified: render one classified row as a Rust const element
//!
//! ## Contract
//!
//! - `Fn(Row:&Project::Classified) -> TokenStream`: render one classified row
//!   as a Rust const element through `quote!`.

/// Render one classified row as a Rust const element.
pub fn Fn(Row:&Project::Classified::Struct) -> TokenStream {

	let Source = &Row.Source;

	let ID = &Row.ID;

	let Reason = &Row.Reason;

	quote! { Classified { Source: #Source, ID: #ID, Reason: #Reason } }
}

use proc_macro2::TokenStream;

use quote::quote;

use crate::Derive::Transport::Project;
