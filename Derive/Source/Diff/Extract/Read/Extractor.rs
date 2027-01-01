//! # Derive::Diff::Extract::Read::Extractor: The realization selection pass.
//!
//! ## Contract
//!
//! - `ReadExtractorRow`: The realization selection pass.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Diff::Extract::Read`; the parent module owns the
//!   shared contract.

/// The realization selection pass.
pub struct ReadExtractorRow;

#[path = "Extractor/ImplVisit.rs"]
pub mod ImplVisit;
