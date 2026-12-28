//! # Derive::Implementation::Record::Table::RestSurfaceRow: The Rest surface fact row.
//!
//! ## Contract
//!
//! - `Struct`: The Rest surface fact row.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::Table`; the parent module
//!   owns the shared contract.

/// The Rest surface fact row.
#[derive(Deserialize)]
pub(crate) struct Struct {

	/// The surface id.
	pub(crate) ID:String,

	/// The plane.
	pub(crate) Plane:String,

	/// The mechanism.
	pub(crate) Mechanism:String,

	/// The fact status.
	pub(crate) Status:String,

	/// The derivation.
	pub(crate) Derivation:String,
}

use serde::{Deserialize, Serialize};
