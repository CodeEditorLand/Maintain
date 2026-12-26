//! # Derive::IPC::Extract::Extractor: The selection pass.
//!
//! ## Contract
//!
//! - `Struct`: The selection pass.
//!
//! ## Limits
//!
//! - One leaf of `Derive::IPC::Extract`; the parent module owns the shared
//!   contract.

/// The selection pass.
pub(crate) struct Struct<'a> {

	/// The exact source text, for annotation slices.
	pub(crate) Text:&'a str,

	/// The constant that names the channel.
	pub(crate) Constant:&'a str,

	/// The class that declares the call site.
	pub(crate) Class:&'a str,

	/// The method to extract.
	pub(crate) Method:&'a str,
}

#[path = "Extractor/ImplVisit.rs"]
pub mod ImplVisit;

use crate::Derive::IPC::Extract::Constant::Fn as Constant;
