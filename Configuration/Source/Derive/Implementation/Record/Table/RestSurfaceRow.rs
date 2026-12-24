//! # Derive::Implementation::Record::Table::RestSurfaceRow: The Rest surface fact row.
//!
//! ## Contract
//!
//! - `Struct`: The Rest surface fact row.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::Table`; the parent module owns the shared contract.

use serde::{Deserialize, Serialize};

/// The Rest surface fact row.
#[derive(Deserialize)]
pub(crate) struct Struct {
	/// The surface id.
	ID:String,

	/// The plane.
	Plane:String,

	/// The mechanism.
	Mechanism:String,

	/// The fact status.
	Status:String,

	/// The derivation.
	Derivation:String,
}
