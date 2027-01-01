//! # Oracle::Module::Sheet: the text, its identity and the offsets evidence is measured in
//!
//! ## Contract
//!
//! - `ModuleSheet`: the text, its identity, and the offsets evidence is
//!   measured in.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Module`; the parent module owns the shared contract.

pub mod Record;

/// The text, its identity, and the offsets evidence is measured in.
pub struct ModuleSheet<'a> {
	pub Text: &'a str,

	pub Path: &'a str,

	pub Revision: &'a str,

	pub Digest: String,
}
