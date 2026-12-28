//! # Derive::Registration::Extract::Found: What one pass produced.
//!
//! ## Contract
//!
//! - `Struct`: what one pass produced.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Registration::Extract`; the parent module owns the
//!   shared contract.

/// What one pass produced.
pub struct Struct {

	/// The registrations it understood.
	pub Records:Vec<Service::Struct>,

	/// Every call site whose callee is `registerSingleton` or `services.set`
	/// on `services`.
	pub Candidate:u32,
}

use crate::Derive::Registration::Project::Service;
