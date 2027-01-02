//! # Manual::Render::Join_Flavor_Plain: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Join_Flavor_Plain` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Values: &[String]) -> String {
	match Values.is_empty() {
		true => String::from("Default (no overlay)"),

		false => {
			Values
				.iter()
				.map(|Each| format!("`{Each}`"))
				.collect::<Vec<_>>()
				.join(" + ")
		},
	}
}
