//! # Derive::IPC::Extract::Extractor: The selection pass.
//!
//! ## Contract
//!
//! - `ExtractExtractorRowType`: The selection pass.
//!
//! ## Limits
//!
//! - One leaf of `Derive::IPC::Extract`; the parent module owns the shared
//!   contract.

/// The selection pass.
pub struct ExtractExtractorRowType<'a> {
	/// The exact source text, for annotation slices.
	pub Text: &'a str,

	/// The constant that names the channel.
	pub Constant: &'a str,

	/// The class that declares the call site.
	pub Class: &'a str,

	/// The method to extract.
	pub Method: &'a str,
}

#[path = "Extractor/ImplVisit.rs"]
pub mod ImplVisit;

use crate::IPC::Extract::Constant::Fn as Constant;
