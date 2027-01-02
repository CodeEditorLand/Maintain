//! # Manual::Render::Code: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Code` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Value: &str) -> String { format!("`{}`", Escape_Cell(Value)) }


use super::Escape_Cell::Fn as Escape_Cell;
