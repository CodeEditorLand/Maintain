//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Rust::RustCollector::Record: Record one call for every concrete `sky://` wire.
//!
//! ## Contract
//!
//! - `Method `Record``: record one call for every concrete `sky://` wire its
//!   argument at `Index` resolves to.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveSkyChannel::SkyChannel::Extract::Emit::Rust::RustCollector`; the
//!   parent module owns the shared contract.

impl RustRustCollector<'_> {
	/// Record one call for every concrete `sky://` wire its argument at
	/// `Index` resolves to.
	pub fn Record(
		&mut self,

		Arguments: &syn::punctuated::Punctuated<syn::Expr, syn::Token![,]>,

		Index: usize,
	) {
		let Target = match Arguments
			.iter()
			.nth(Index)
			.and_then(|Each| self.Resolve(Each))
		{
			Some(Value) => Value,

			None => return,
		};

		for Wire in self.Expand(&Target) {
			self.Found.push(Emit::ProjectEmit {
				File: self.File.clone(),
				Name: Wire,
			});
		}
	}
}

use crate::SkyChannel::{
	Extract::Emit::Rust::RustCollector::RustRustCollector,
	Project::Emit,
};
