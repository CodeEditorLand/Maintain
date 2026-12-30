//! # DeriveChannel::Channel::Extract::Table: The invocation's grammar: `Variant => "wire",` repeated.
//!
//! ## Contract
//!
//! - `Struct`: the invocation's grammar: `Variant => "wire",` repeated.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract`; the parent module owns the shared
//!   contract.

/// The invocation's grammar: `Variant => "wire",` repeated.
pub struct Struct {
	/// The pairs, in source order.
	pub Pair:Vec<(String, String)>,
}

#[path = "Table/ImplParse.rs"]
pub mod ImplParse;
