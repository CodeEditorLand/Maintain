//! # Oracle::Module::Sheet: the text, its identity and the offsets evidence is measured in
//!
//! ## Contract
//!
//! - `Struct`: the text, its identity, and the offsets evidence is measured in.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Module`; the parent module owns the shared contract.

pub(crate) mod Record;

/// The text, its identity, and the offsets evidence is measured in.
pub(crate) struct Struct<'a> {

	pub(crate) Text:&'a str,

	pub(crate) Path:&'a str,

	pub(crate) Revision:&'a str,

	pub(crate) Digest:String,
}
