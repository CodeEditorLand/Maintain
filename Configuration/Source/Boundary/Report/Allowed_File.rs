//! # Boundary::Report::Allowed_File: the one research-named allowed file
//!
//! ## Contract
//!
//! - `Fn(Element, Relative) -> bool`: whether `Relative` is Maintain's
//!   key-sorting formatter, not research keys.
//!
//! ## Limits
//!
//! - Allows only `Maintain`'s `Configuration/Source/Format/Keys.rs`.

/// Whether `Relative` is Maintain's key-sorting formatter, not research keys.
pub(in crate::Boundary) fn Fn(Element:&str, Relative:&str) -> bool {

	Element == "Maintain" && Relative == "Configuration/Source/Format/Keys.rs"
}
