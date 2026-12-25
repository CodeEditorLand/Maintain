//! # Derive::Command::Extract::Extractor: The selection pass.
//!
//! ## Contract
//!
//! - `Struct`: The selection pass.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Command::Extract`; the parent module owns the shared
//!   contract.

/// The selection pass.
pub(crate) struct Struct;

#[path = "Extractor/ImplVisit.rs"]
pub mod ImplVisit;
