//! # Implementation::Record::Table::RestSurfaceRow: The Rest surface fact row.
//!
//! ## Contract
//!
//! - `Struct`: The Rest surface fact row.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Record::Table`; the parent module
//!   owns the shared contract.

/// The Rest surface fact row.
#[derive(Deserialize)]
pub struct Struct {
	/// The surface id.
	pub ID:String,

	/// The plane.
	pub Plane:String,

	/// The mechanism.
	pub Mechanism:String,

	/// The fact status.
	pub Status:String,

	/// The derivation.
	pub Derivation:String,
}

use serde::{Deserialize, Serialize};
