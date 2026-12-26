//! # Derive::Reverse::Sender::Patterns: The compiled patterns one sender scan reuses.
//!
//! ## Contract
//!
//! - `Struct`: the compiled patterns one sender scan reuses.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Sender`; the parent module owns the shared
//!   contract.

/// The compiled patterns one sender scan reuses.
pub(crate) struct Struct {

	pub(crate) Prefilter:Regex,

	pub(crate) Send:Regex,

	pub(crate) Helper:Regex,

	pub(crate) Language:Regex,

	pub(crate) Resolve:Regex,

	pub(crate) Format:Regex,

	pub(crate) Prefix:Regex,

	pub(crate) Literal:Regex,

	pub(crate) Suffix:Regex,

	pub(crate) Invoke:Regex,

	pub(crate) FS:Regex,

	pub(crate) TreeView:Regex,
}

#[path = "Patterns/Fn.rs"]
pub mod Fn;

use regex::Regex;
