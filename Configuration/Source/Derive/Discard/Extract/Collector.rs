//! # Derive::Discard::Extract::Collector: The one selection pass over the parsed file.
//!
//! ## Contract
//!
//! - `Struct`: The one selection pass over the parsed file.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Discard::Extract`; the parent module owns the shared contract.

use crate::Derive::Discard::Project::Record;

/// The one selection pass over the parsed file.
pub(crate) struct Struct {
	/// The repository-relative file the call sites were read from.
	File:String,

	/// The acknowledgements found, in source order.
	Found:Vec<crate::Derive::Discard::Project::Record::Struct>,
}

pub mod ImplVisit;
