//! # Grammar::Tree::Contract::ModuleTreeDecl: one `ModuleTree!` declaration
//!
//! ## Contract
//!
//! - `ContractModuleTreeDecl`: the Source directory to scan and the surface
//!   table its implemented files must be declared in.
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Tree::Contract`; the parent module owns the shared
//!   contract.

pub(crate) mod Parse;

/// One `ModuleTree!` declaration: the Source directory to scan and the surface
/// table its implemented files must be declared in.
pub(crate) struct ContractModuleTreeDecl {
	/// Optional wrapper module emitted around the derived tree.
	pub(crate) Module: Option<Ident>,

	/// Source directory scanned for `.rs` leaves, relative to the crate
	/// manifest.
	pub(crate) Directory: LitStr,

	/// Surface family prefix (`VSCodeAPI`, `ExtHostRPC`, `VSCode`).
	pub(crate) Family: Option<LitStr>,

	/// Optional Maintain-generated surface table whose surface rows (compact
	/// `STRINGS`/columns or legacy `Surface: "..."` rows) are the authored
	/// data the implemented files must appear in.
	pub(crate) Surfaces: Option<LitStr>,
}

use syn::{Ident, LitStr};
