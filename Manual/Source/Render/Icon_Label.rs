//! # Manual::Render::Icon_Label: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Icon_Label` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Catalog: &Catalog, Key: &str) -> String {
	Catalog
		.Icons
		.iter()
		.find(|Each| Each.Key == Key)
		.map(|Each| Each.Label.clone())
		.unwrap_or_else(|| Key.to_string())
}


use crate::Model::{Catalog};
