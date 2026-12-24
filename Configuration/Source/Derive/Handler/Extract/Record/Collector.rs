//! # Derive::Handler::Extract::Record::Collector: The one selection pass over the parsed file.
//!
//! ## Contract
//!
//! - `Struct`: The one selection pass over the parsed file.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Handler::Extract::Record`; the parent module owns the shared contract.

use crate::Derive::Handler::Override;
use crate::Derive::Handler::Project::Handler;
use crate::Derive::Handler::Project::Wire;

use crate::Derive::Handler::Extract::Record::Wires::Struct as Wires;

/// The one selection pass over the parsed file.
pub(crate) struct Struct<'a> {
	/// The repository-relative file the symbols were read from.
	pub(crate) File:String,

	/// The `::`-joined ARRT module path, when the file is under the tree.
	pub(crate) Module:Option<String>,

	/// The vocabulary/channel wires to resolve an ARRT module against.
	pub(crate) Wires:Option<&'a Wires>,

	/// The symbols found, in source order.
	pub(crate) Found:Vec<Handler::Struct>,

	/// The ARRT module paths with neither a unique wire nor an override row.
	pub(crate) Unresolved:Vec<String>,
}

#[path = "Collector/ImplVisit.rs"]
pub mod ImplVisit;
