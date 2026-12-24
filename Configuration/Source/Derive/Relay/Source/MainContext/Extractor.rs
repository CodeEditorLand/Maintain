//! # Derive::Relay::Source::MainContext::Extractor: The selection pass.
//!
//! ## Contract
//!
//! - `Struct`: The selection pass.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Source::MainContext`; the parent module owns the shared contract.

use crate::Derive::Relay::Source::MainContext::Struct;

/// The selection pass.
pub(crate) struct Struct<'a> {
	/// The repository-relative path, for refusal messages.
	Path:&'a str,
}

pub mod ImplVisit;
