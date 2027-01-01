//! # Grammar::Tree::Emit::EmitModuleTree: render the derived module tree
//!
//! ## Contract
//!
//! - `Fn(Node:&TreeDirectory) -> TokenStream`: render `Node` as nested inline
//!   `pub mod` blocks with `#[path]` leaves. A directory whose name matches a
//!   leaf is skipped: the leaf owns the module (`Foo.rs` + `Foo/`).
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Tree::Emit`; the parent module owns the shared
//!   contract.

/// Render `Node` as nested inline `pub mod` blocks with `#[path]` leaves.
pub(crate) fn Fn(Node: &TreeDirectory) -> proc_macro2::TokenStream {
	let mut Out = proc_macro2::TokenStream::new();

	let Leaf_Modules: Vec<&str> =
		Node.Leaves.iter().map(|(Module, _)| Module.as_str()).collect();

	for (Name, Child) in &Node.Directories {
		// A `.rs` leaf and its same-named child directory are one module; the
		// leaf already declares the module, so the directory adds no second
		// inline module of the same name.
		if Leaf_Modules.iter().any(|Module| *Module == Name.as_str()) {
			continue;
		}

		let Ident = Ident::new(Name, proc_macro2::Span::call_site());

		let Body = super::EmitModuleTree::Fn(Child);

		Out.extend(quote! {
			/// Derived module directory.
			pub mod #Ident {
				#Body
			}
		});
	}

	for (Module, File) in &Node.Leaves {
		let Ident = Ident::new(Module, proc_macro2::Span::call_site());

		let File = LitStr::new(File, proc_macro2::Span::call_site());

		Out.extend(quote! {
			/// Derived module file.
			#[path = #File]
			pub mod #Ident;
		});
	}

	Out
}

use quote::quote;
use syn::{Ident, LitStr};

use crate::Tree::Contract::TreeDirectory::ContractTreeDirectory as TreeDirectory;
