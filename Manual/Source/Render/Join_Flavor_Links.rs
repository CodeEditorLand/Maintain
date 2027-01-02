//! # Manual::Render::Join_Flavor_Links: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Join_Flavor_Links` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Prefix: &str, Values: &[String]) -> String {
	match Values.is_empty() {
		true => Flavor_Link(Prefix, "Default"),

		false => {
			Values
				.iter()
				.map(|Each| Flavor_Link(Prefix, Each))
				.collect::<Vec<_>>()
				.join(" + ")
		},
	}
}


use super::Flavor_Link::Fn as Flavor_Link;
