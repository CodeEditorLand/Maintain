//! # Derive::Implementation::Record::Table::HandlerEntry: One generated handler registry row.
//!
//! ## Contract
//!
//! - `Struct`: One generated handler registry row.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::Table`; the parent module
//!   owns the shared contract.

/// One generated handler registry row.
#[derive(Deserialize)]
pub(crate) struct Struct {

	/// The handler function name.
	pub(crate) FunctionName:String,

	/// The wire name.
	pub(crate) WireName:String,

	/// The handler file.
	pub(crate) File:String,

	/// The handler module.
	pub(crate) Module:String,
}

use serde::{Deserialize, Serialize};
