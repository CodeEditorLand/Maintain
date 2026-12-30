//! # DeriveReverse::Reverse::Project::Policy::Kind: one authored route kind override for a route key.
//!
//! ## Contract
//!
//! - `Struct`: one authored route kind override for a route key, with its
//!   reason.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Project::Policy`; the parent module owns the
//!   shared contract.

/// One authored route kind override for a route key.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The route kinds (`Notification`, `Request`, or both).
	pub Kinds:Vec<String>,

	/// Why the kind is authored instead of derived.
	pub Reason:String,
}
