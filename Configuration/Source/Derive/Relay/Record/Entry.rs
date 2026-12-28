//! # Derive::Relay::Record::Entry: One table row in declaration order.
//!
//! ## Contract
//!
//! - `Struct`: One table row in declaration order.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record`; the parent module owns the shared
//!   contract.

/// One table row in declaration order.
pub struct Struct {

	/// The exact object key, `<Shape>/$<method>`.
	pub Key:String,

	/// The shape part of the key.
	pub Shape:String,

	/// The method part of the key, including its leading `$`.
	pub Method:String,

	/// The Mountain wire method name the key maps to.
	pub Wire:String,
}
