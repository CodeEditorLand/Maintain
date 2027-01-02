//! # Manual::Render::Link: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Link` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Label: &str, URL: &str) -> String {
	format!("[{}]({})", Escape_Cell(Label), URL)
}


use super::Escape_Cell::Fn as Escape_Cell;
