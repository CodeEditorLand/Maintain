//! # Manual::Render::Icon_Image: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Icon_Image` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(
	Catalog: &Catalog,

	Key: &str,

	Prefix: &str,

	Alt: &str,

	Size: u32,
) -> String {
	let Alt = match Alt.is_empty() {
		true => Icon_Label(Catalog, Key),

		false => Alt.to_string(),
	};

	format!(
		"<img src=\"{}/{}/icon.png\" width=\"{}\" height=\"{}\" alt=\"{}\" />",
		Prefix.trim_end_matches('/'),
		Key,
		Size,
		Size,
		Escape_Attr(&Alt)
	)
}


use crate::Model::{Catalog};

use super::Icon_Label::Fn as Icon_Label;
use super::Escape_Attr::Fn as Escape_Attr;
