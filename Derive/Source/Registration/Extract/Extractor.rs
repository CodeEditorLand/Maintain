//! # Derive::Registration::Extract::Extractor: The registration selection pass.
//!
//! ## Contract
//!
//! - `ExtractExtractorRowType`: the registration selection pass.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Registration::Extract`; the parent module owns the
//!   shared contract.

/// The registration selection pass.
pub struct ExtractExtractorRowType;

#[path = "Extractor/ImplVisit.rs"]
pub mod ImplVisit;
