//! # DeriveDTO::DTO::Raw::Wire_Pair: One parsed wire pair of the `DefineTargets!` macro.
//!
//! ## Contract
//!
//! - `Struct`: One parsed wire pair of the `DefineTargets!` macro.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Raw`; the parent module owns the shared
//!   contract.

/// One parsed wire pair of the `DefineTargets!` macro.
pub struct Struct {
	pub Variant:syn::Ident,

	Arrow:syn::Token![=>],

	pub Wire:LitStr,
}

#[path = "Wire_Pair/ImplParse.rs"]
pub mod ImplParse;

use syn::{
	Attribute,
	Fields,
	GenericArgument,
	Item,
	Lit,
	LitStr,
	PathArguments,
	Type,
	parse::Parser as _,
};
