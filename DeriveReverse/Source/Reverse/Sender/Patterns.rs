//! # DeriveReverse::Reverse::Sender::Patterns: The compiled patterns one sender scan reuses.
//!
//! ## Contract
//!
//! - `SenderPatterns`: the compiled patterns one sender scan reuses.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender`; the parent module owns the
//!   shared contract.

/// The compiled patterns one sender scan reuses.
#[derive(Clone)]
pub struct SenderPatterns {
	pub Prefilter: Regex,

	pub Send: Regex,

	pub Helper: Regex,

	pub Language: Regex,

	pub Resolve: Regex,

	pub Format: Regex,

	pub Prefix: Regex,

	pub Literal: Regex,

	pub Suffix: Regex,

	pub Invoke: Regex,

	pub FS: Regex,

	pub TreeView: Regex,
}

#[path = "Patterns/Fn.rs"]
pub mod Fn;

// Canonical DeriveReverseSenderPatterns Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	SenderPatternsKind,
	"DeriveReverseSenderPatterns",
	SenderPatterns,
	Columns = [
		"Prefilter",
		"Send",
		"Helper",
		"Language",
		"Resolve",
		"Format",
		"Prefix",
		"Literal",
		"Suffix",
		"Invoke",
		"FS",
		"TreeView"
	]
);

/// Canonical Container row for one SenderPatterns.
pub type SenderPatternsContainer = Carrier::Row<SenderPatternsKind>;

impl SenderPatterns {
	/// Wraps this SenderPatterns row as one canonical Container row.
	pub fn As_Container(&self) -> SenderPatternsContainer {
		SenderPatternsContainer::From_Body(
			String::from("DeriveReverseSenderPatterns"),
			self.clone(),
		)
	}
}

use regex::Regex;
