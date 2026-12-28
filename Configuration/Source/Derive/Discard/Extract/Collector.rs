//! # Derive::Discard::Extract::Collector: The one selection pass over the parsed file.
//!
//! ## Contract
//!
//! - `Struct`: The one selection pass over the parsed file.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Discard::Extract`; the parent module owns the shared
//!   contract.

/// The one selection pass over the parsed file.
pub(crate) struct Struct {

	/// The repository-relative file the call sites were read from.
	pub(crate) File:String,

	/// The acknowledgements found, in source order.
	pub(crate) Found:Vec<crate::Derive::Discard::Project::Record::Struct>,
}

#[path = "Collector/ImplVisit.rs"]
pub mod ImplVisit;

use crate::Derive::Discard::Project::Record;
