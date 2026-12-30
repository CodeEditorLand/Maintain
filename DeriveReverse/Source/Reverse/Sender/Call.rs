//! # DeriveReverse::Reverse::Sender::Call: One parsed Rust call: callee name, byte index and top-level arguments.
//!
//! ## Contract
//!
//! - `Struct`: one parsed Rust call: callee name, byte index and top-level
//!   arguments.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender`; the parent module owns the shared
//!   contract.

/// One parsed Rust call: callee name, byte index and top-level arguments.
pub struct Struct {
	pub Name:String,

	pub Index:usize,

	pub Args:Vec<String>,
}
