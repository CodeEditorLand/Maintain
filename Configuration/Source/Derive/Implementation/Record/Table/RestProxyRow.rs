//! # Derive::Implementation::Record::Table::RestProxyRow: The Rest proxy fact row.
//!
//! ## Contract
//!
//! - `Struct`: The Rest proxy fact row.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::Table`; the parent module
//!   owns the shared contract.

/// The Rest proxy fact row.
#[derive(Deserialize)]
pub(crate) struct Struct {

	/// The proxy id.
	pub(crate) ID:String,

	/// The interface name.
	pub(crate) Interface:String,

	/// The declaring module.
	pub(crate) Module:String,

	/// The side.
	pub(crate) Side:String,

	/// The derivation.
	pub(crate) Derivation:String,
}

use serde::{Deserialize, Serialize};
