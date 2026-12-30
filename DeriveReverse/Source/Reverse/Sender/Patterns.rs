//! # DeriveReverse::Reverse::Sender::Patterns: The compiled patterns one sender scan reuses.
//!
//! ## Contract
//!
//! - `Struct`: the compiled patterns one sender scan reuses.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender`; the parent module owns the shared
//!   contract.

/// The compiled patterns one sender scan reuses.
pub struct Struct {
	pub Prefilter:Regex,

	pub Send:Regex,

	pub Helper:Regex,

	pub Language:Regex,

	pub Resolve:Regex,

	pub Format:Regex,

	pub Prefix:Regex,

	pub Literal:Regex,

	pub Suffix:Regex,

	pub Invoke:Regex,

	pub FS:Regex,

	pub TreeView:Regex,
}

#[path = "Patterns/Fn.rs"]
pub mod Fn;

use regex::Regex;
