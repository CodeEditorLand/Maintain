//! # Derive::Relay::Check::Report: Resolved and unresolved keys plus dangling values.
//!
//! ## Contract
//!
//! - `Struct`: Resolved and unresolved keys plus dangling values.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Check`; the parent module owns the shared
//!   contract.

/// Resolved and unresolved keys plus dangling values.
pub struct Struct {

	/// Table keys whose shape and method both exist in `MainContext`.
	pub Resolved:Vec<String>,

	/// Table keys absent from `MainContext`, in declaration order.
	pub Unresolved:Vec<String>,

	/// `(Key, Wire)` rows whose wire resolves against no vocabulary
	/// source.
	pub Dangling:Vec<(String, String)>,

	/// `(Key, Evidence)` rows whose wire resolved.
	pub Evidence:Vec<(String, String)>,
}
