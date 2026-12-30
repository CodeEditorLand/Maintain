//! # DeriveDiscard::Discard::Extract::Collector: The one selection pass over the parsed file.
//!
//! ## Contract
//!
//! - `Struct`: The one selection pass over the parsed file.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDiscard::Discard::Extract`; the parent module owns the shared
//!   contract.

/// The one selection pass over the parsed file.
pub struct Struct {
	/// The repository-relative file the call sites were read from.
	pub File:String,

	/// The acknowledgements found, in source order.
	pub Found:Vec<crate::Discard::Project::Record::Struct>,
}

#[path = "Collector/ImplVisit.rs"]
pub mod ImplVisit;

use crate::Discard::Project::Record;
