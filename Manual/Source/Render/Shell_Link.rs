//! # Manual::Render::Shell_Link: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Shell_Link` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Prefix: &str, Name: &str) -> String {
	format!(
		"[{}]({Prefix}Shells/{}.md)",
		Escape_Cell(Name),
		Paths::Shell_Slug(Name)
	)
}


use crate::{Paths};

use super::Escape_Cell::Fn as Escape_Cell;
