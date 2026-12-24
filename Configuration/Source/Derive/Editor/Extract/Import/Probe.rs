//! # Derive::Editor::Extract::Import::Probe: The declaration probe.
//!
//! ## Contract
//!
//! - `Struct`: The declaration probe.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Import`; the parent module owns the shared contract.

/// The declaration probe.
pub(crate) struct Struct<'a> {
	/// The class name to look for.
	Type:&'a str,
}

pub mod ImplVisit;
