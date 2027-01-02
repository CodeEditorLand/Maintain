//! # Manual::Render::Flavor_Link: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Flavor_Link` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Prefix: &str, Name: &str) -> String {
	format!("[{}]({Prefix}Flavors/{}.md)", Escape_Cell(Name), Name)
}


use super::Escape_Cell::Fn as Escape_Cell;
