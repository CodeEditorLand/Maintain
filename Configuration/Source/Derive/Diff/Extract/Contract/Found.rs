//! # Derive::Diff::Extract::Contract::Found: What one pass produced.
//!
//! ## Contract
//!
//! - `Struct`: What one pass produced.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Diff::Extract::Contract`; the parent module owns the shared contract.

use crate::Derive::Diff::Project::Realization;
use crate::Derive::Diff::Project::Receipt;

/// What one pass produced.
pub struct Struct {
	/// The realizations it understood.
	pub Records:Vec<Realization::Struct>,

	/// Every plain object-property member of the factory object, readable or
	/// not.
	pub Candidate:u32,
}
