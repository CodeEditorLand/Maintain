//! # Implementation::Record::Table::RestProxyRow: The Rest proxy fact row.
//!
//! ## Contract
//!
//! - `Struct`: The Rest proxy fact row.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Record::Table`; the parent module owns the
//!   shared contract.

/// The Rest proxy fact row.
#[derive(Deserialize)]
pub struct Struct {
	/// The proxy id.
	pub ID:String,

	/// The interface name.
	pub Interface:String,

	/// The declaring module.
	pub Module:String,

	/// The side.
	pub Side:String,

	/// The derivation.
	pub Derivation:String,
}

use serde::{Deserialize, Serialize};
