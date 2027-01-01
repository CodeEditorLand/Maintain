//! # DeriveHandler::Handler::Extract::Record::Collector: The one selection pass over the parsed file.
//!
//! ## Contract
//!
//! - `RecordCollector`: The one selection pass over the parsed file.
//!
//! ## Limits
//!
//! - One leaf of `DeriveHandler::Handler::Extract::Record`; the parent module
//!   owns the shared contract.

/// The one selection pass over the parsed file.
pub struct RecordCollector<'a> {
	/// The repository-relative file the symbols were read from.
	pub File: String,

	/// The `::`-joined ARRT module path, when the file is under the tree.
	pub Module: Option<String>,

	/// The vocabulary/channel wires to resolve an ARRT module against.
	pub Wires: Option<&'a Wires>,

	/// The symbols found, in source order.
	pub Found: Vec<Handler::ProjectHandlerRow>,

	/// The ARRT module paths with neither a unique wire nor an override row.
	pub Unresolved: Vec<String>,
}

#[path = "Collector/ImplVisit.rs"]
pub mod ImplVisit;

use crate::Handler::{
	Extract::Record::Wires::RecordWires as Wires,
	Project::Handler,
};
