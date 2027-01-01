//! # Grammar::Tree::Emit::Entry: parse and expand one `ModuleTree!` declaration
//!
//! ## Contract
//!
//! - `Fn(Input:TokenStream) -> TokenStream`: parse one `ModuleTree!`
//!   declaration and expand it, turning a refusal into a compile error.
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Tree::Emit`; the parent module owns the shared
//!   contract.

/// Parse and expand one `ModuleTree!` declaration.
pub(crate) fn Fn(Input: TokenStream) -> TokenStream {
	let Decl = match syn::parse::<ModuleTreeDecl>(Input) {
		Ok(Each) => Each,

		Err(Why) => return Why.to_compile_error().into(),
	};

	match crate::Tree::Emit::ExpandModuleTree::Fn(Decl) {
		Ok(Each) => Each.into(),

		Err(Why) => Why.to_compile_error().into(),
	}
}

use proc_macro::TokenStream;

use crate::Tree::Contract::ModuleTreeDecl::ContractModuleTreeDecl as ModuleTreeDecl;
