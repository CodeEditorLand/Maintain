//! # Manual::Render::Escape_Attr: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Escape_Attr` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Value: &str) -> String {
	Value
		.replace('&', "&amp;")
		.replace('"', "&quot;")
		.replace('<', "&lt;")
		.replace('>', "&gt;")
}
