//! # Derive::Relay::Record::Table::Extractor: The selection pass.
//!
//! ## Contract
//!
//! - `TableExtractorRow`: The selection pass.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record::Table`; the parent module owns the
//!   shared contract.

/// The selection pass.
pub struct TableExtractorRow<'a> {
	/// The repository-relative path, for refusal messages.
	pub Path: &'a str,
}

#[path = "Extractor/ImplVisit.rs"]
pub mod ImplVisit;
