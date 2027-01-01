//! # Derive::Command::Extract::Extractor: The selection pass.
//!
//! ## Contract
//!
//! - `ExtractExtractorRowType`: The selection pass.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Command::Extract`; the parent module owns the shared
//!   contract.

/// The selection pass.
pub struct ExtractExtractorRowType;

#[path = "Extractor/ImplVisit.rs"]
pub mod ImplVisit;
