//! # Derive::Implementation::Record::Table::HandlerEntry: One generated handler registry row.
//!
//! ## Contract
//!
//! - `Struct`: One generated handler registry row.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::Table`; the parent module owns the shared contract.

use serde::{Deserialize, Serialize};

/// One generated handler registry row.
#[derive(Deserialize)]
pub(crate) struct Struct {
	/// The handler function name.
	FunctionName:String,

	/// The wire name.
	WireName:String,

	/// The handler file.
	File:String,

	/// The handler module.
	Module:String,
}
