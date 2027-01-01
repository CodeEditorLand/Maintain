//! # Derive::IPC::Extract::Request: What one extraction is asked for.
//!
//! ## Contract
//!
//! - `ExtractRequestRow`: What one extraction is asked for.
//!
//! ## Limits
//!
//! - One leaf of `Derive::IPC::Extract`; the parent module owns the shared
//!   contract.

/// What one extraction is asked for.
pub struct ExtractRequestRow<'a> {
	/// The exact source text that was read.
	pub Text: &'a str,

	/// The repository-relative path it was read from.
	pub Path: &'a str,

	/// The constant that names the channel.
	pub Constant: &'a str,

	/// The class that declares the call site.
	pub Class: &'a str,

	/// The method to extract.
	pub Method: &'a str,
}

use crate::IPC::Extract::Constant::Fn as Constant;
