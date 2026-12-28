//! # Derive::Relay::Record::Table::Extractor: The selection pass.
//!
//! ## Contract
//!
//! - `Struct`: The selection pass.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record::Table`; the parent module owns the
//!   shared contract.

/// The selection pass.
pub(crate) struct Struct<'a> {

	/// The repository-relative path, for refusal messages.
	pub(crate) Path:&'a str,
}

#[path = "Extractor/ImplVisit.rs"]
pub mod ImplVisit;
