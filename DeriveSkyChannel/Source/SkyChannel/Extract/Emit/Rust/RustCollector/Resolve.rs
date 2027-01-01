//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Rust::RustCollector::Resolve: The channel target an expression resolves to, when it resolves.
//!
//! ## Contract
//!
//! - `Method `Resolve``: the channel target an expression resolves to, when it
//!   resolves.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveSkyChannel::SkyChannel::Extract::Emit::Rust::RustCollector`; the
//!   parent module owns the shared contract.

impl RustRustCollector<'_> {
	/// The channel target an expression resolves to, when it resolves.
	pub fn Resolve(&self, Expression: &syn::Expr) -> Option<Target> {
		Resolve_Expression(
			Expression,
			&self.Scopes,
			self.Consts,
			self.Tuples,
			self.Events,
		)
	}
}

use crate::SkyChannel::Extract::Emit::{
	Resolve::Resolve_Expression::Fn as Resolve_Expression,
	Rust::RustCollector::RustRustCollector,
	Target::Enum as Target,
};
