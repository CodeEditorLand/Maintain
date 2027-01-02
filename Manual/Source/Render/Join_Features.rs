//! # Manual::Render::Join_Features: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Join_Features` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Features: &[String]) -> String {
	match Features.is_empty() {
		true => String::from("none"),

		false => format!("`{}`", Features.join(", ")),
	}
}
