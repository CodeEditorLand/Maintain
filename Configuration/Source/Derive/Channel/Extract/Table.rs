//! # Derive::Channel::Extract::Table: The invocation's grammar: `Variant => "wire",` repeated.
//!
//! ## Contract
//!
//! - `Struct`: the invocation's grammar: `Variant => "wire",` repeated.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Channel::Extract`; the parent module owns the shared
//!   contract.

/// The invocation's grammar: `Variant => "wire",` repeated.
pub(crate) struct Struct {

	/// The pairs, in source order.
	pub(crate) Pair:Vec<(String, String)>,
}

#[path = "Table/ImplParse.rs"]
pub mod ImplParse;
