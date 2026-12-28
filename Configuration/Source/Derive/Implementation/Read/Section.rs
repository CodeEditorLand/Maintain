//! # Derive::Implementation::Read::Section: One named TypeScript const block up to its closing `];` or `};`.
//!
//! ## Contract
//!
//! - `Fn`: One named TypeScript const block up to its closing `];` or `};`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Read`; the parent module owns the
//!   shared contract.

/// One named TypeScript const block up to its closing `];` or `};`.
pub(crate) fn Fn<'a>(Text:&'a str, Marker:&str) -> Option<&'a str> {

	let Start = Text.find(Marker)?;

	let Rest = &Text[Start..];

	let End = Rest.find("\n];").or_else(|| Rest.find("\n};"))?;

	Some(&Rest[..End])
}
