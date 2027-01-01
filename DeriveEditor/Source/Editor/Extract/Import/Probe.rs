//! # DeriveEditor::Editor::Extract::Import::Probe: The declaration probe.
//!
//! ## Contract
//!
//! - `ImportProbe`: The declaration probe.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import`; the parent module
//!   owns the shared contract.

/// The declaration probe.
pub struct ImportProbe<'a> {
	/// The class name to look for.
	pub Type: &'a str,
}

#[path = "Probe/ImplVisit.rs"]
pub mod ImplVisit;
