//! # Derive::Reverse::Sender::Call: One parsed Rust call: callee name, byte index and top-level arguments.
//!
//! ## Contract
//!
//! - `Struct`: one parsed Rust call: callee name, byte index and top-level
//!   arguments.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Sender`; the parent module owns the shared
//!   contract.

/// One parsed Rust call: callee name, byte index and top-level arguments.
pub(crate) struct Struct {

	pub(crate) Name:String,

	pub(crate) Index:usize,

	pub(crate) Args:Vec<String>,
}
