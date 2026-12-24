//! # Derive::SkyChannel::Extract::Emit::Rust::RustCollector::Resolve: The channel target an expression resolves to, when it resolves.
//!
//! ## Contract
//!
//! - `Method `Resolve``: the channel target an expression resolves to, when it
//!   resolves.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Emit::Rust::RustCollector`; the
//!   parent module owns the shared contract.

use crate::Derive::SkyChannel::Extract::Emit::Resolve::Resolve_Expression::Fn as Resolve_Expression;
use crate::Derive::SkyChannel::Extract::Emit::Rust::RustCollector::Struct;
use crate::Derive::SkyChannel::Extract::Emit::Target::Enum as Target;

impl Struct<'_> {
	/// The channel target an expression resolves to, when it resolves.
	pub(crate) fn Resolve(&self, Expression:&syn::Expr) -> Option<Target> {
		Resolve_Expression(
			Expression,
			&self.Scopes,
			self.Consts,
			self.Tuples,
			self.Events,
		)
	}
}
