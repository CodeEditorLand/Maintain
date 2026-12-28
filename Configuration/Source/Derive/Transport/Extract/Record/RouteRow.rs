//! # Derive::Transport::Extract::Record::RouteRow: One generated Water route row.
//!
//! ## Contract
//!
//! - `Struct`: one generated Water route row.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Extract::Record`; the parent module owns
//!   the shared contract.

/// One generated Water route row.
#[derive(Debug, Clone)]
pub struct Struct {

	/// The stable row id.
	pub ID:String,

	/// `Route`, `Combination`, `Profile` or `Overlay`.
	pub Kind:String,

	/// The transport dimension value.
	pub Transport:String,

	/// The route/preset name.
	pub Route:String,
}
