//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Call::Emitter: Whether one callee identifier is an emitter call.
//!
//! ## Contract
//!
//! - `Fn`: whether one callee identifier is an emitter call.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Emit::Call`; the parent module
//!   owns the shared contract.

/// Whether one callee identifier is an emitter call.
pub fn Fn(Name:&str) -> bool {

	Name.starts_with("Emit")

		|| Name == "emit"
		|| Name == "emit_str"
		|| Name == "emit_to"
}
