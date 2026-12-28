//! # Derive::Implementation::Record::Table::Registry: The generated handler registry.
//!
//! ## Contract
//!
//! - `Struct`: The generated handler registry.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::Table`; the parent module
//!   owns the shared contract.

/// The generated handler registry.
#[derive(Deserialize)]
pub(crate) struct Struct {

	/// The handler rows.
	pub(crate) Handlers:Vec<HandlerEntry>,
}

use serde::{Deserialize, Serialize};

use crate::Derive::Implementation::Record::Table::HandlerEntry::Struct as HandlerEntry;
