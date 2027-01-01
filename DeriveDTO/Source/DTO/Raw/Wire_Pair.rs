//! # DeriveDTO::DTO::Raw::Wire_Pair: One parsed wire pair of the `DefineTargets!` macro.
//!
//! ## Contract
//!
//! - `RawWire_Pair`: One parsed wire pair of the `DefineTargets!` macro.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Raw`; the parent module owns the shared
//!   contract.

/// One parsed wire pair of the `DefineTargets!` macro.
#[derive(Clone)]
pub struct RawWire_Pair {
	pub Variant: syn::Ident,

	Arrow: syn::Token![=>],

	pub Wire: LitStr,
}

#[path = "Wire_Pair/ImplParse.rs"]
pub mod ImplParse;

// Canonical DeriveDTORawWire_Pair Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RawWire_PairKind,
	"DeriveDTORawWire_Pair",
	RawWire_Pair,
	Columns = ["Variant", "Arrow", "Wire"]
);

/// Canonical Container row for one RawWire_Pair.
pub type RawWire_PairContainer = Carrier::Row<RawWire_PairKind>;

impl RawWire_Pair {
	/// Wraps this RawWire_Pair row as one canonical Container row.
	pub fn As_Container(&self) -> RawWire_PairContainer {
		RawWire_PairContainer::From_Body(
			String::from("DeriveDTORawWire_Pair"),
			self.clone(),
		)
	}
}

use syn::{LitStr, parse::Parser as _};
