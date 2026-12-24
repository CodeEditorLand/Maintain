//! # Derive::IPC::Extract::Extractor: The selection pass.
//!
//! ## Contract
//!
//! - `Struct`: The selection pass.
//!
//! ## Limits
//!
//! - One leaf of `Derive::IPC::Extract`; the parent module owns the shared contract.

use crate::Derive::IPC::Extract::Constant::Fn as Constant;

/// The selection pass.
pub(crate) struct Struct<'a> {
	/// The exact source text, for annotation slices.
	Text:&'a str,

	/// The constant that names the channel.
	Constant:&'a str,

	/// The class that declares the call site.
	Class:&'a str,

	/// The method to extract.
	Method:&'a str,
}

pub mod ImplVisit;
