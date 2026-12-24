//! # Derive::Implementation::Record::Table::RestProxyRow: The Rest proxy fact row.
//!
//! ## Contract
//!
//! - `Struct`: The Rest proxy fact row.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::Table`; the parent module owns the shared contract.

use serde::{Deserialize, Serialize};

/// The Rest proxy fact row.
#[derive(Deserialize)]
pub(crate) struct Struct {
	/// The proxy id.
	ID:String,

	/// The interface name.
	Interface:String,

	/// The declaring module.
	Module:String,

	/// The side.
	Side:String,

	/// The derivation.
	Derivation:String,
}
