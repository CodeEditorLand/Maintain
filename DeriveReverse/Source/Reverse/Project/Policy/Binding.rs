//! # DeriveReverse::Reverse::Project::Policy::Binding: one authored `Shape`/`Proxy` target for a route key.
//!
//! ## Contract
//!
//! - `Struct`: one authored `Shape`/`Proxy` target for a route key, with its
//!   reason.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Project::Policy`; the parent module owns the
//!   shared contract.

/// One authored `Shape`/`Proxy` target for a route key.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The ext-host proxy shape (a `|` union for a dynamic selector).
	pub Shape:String,

	/// The ext-host proxy method (a `|` union for a dynamic selector).
	pub Proxy:String,

	/// Why the target is authored instead of derived.
	pub Reason:String,
}
