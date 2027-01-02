//! # Manual::Render::Render_Template: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Render_Template` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(
	Catalog: &Catalog,

	Key: &str,

	Values: BBTreeMap<String, String>,
) -> Result<String, String> {
	let Source = Catalog
		.Templates
		.get(Key)
		.map(String::as_str)
		.unwrap_or_else(|| Text::Defaults::Fn(Key));

	let Text = Text::Resolve::Fn(Source, &Values, Key)?;

	let cx = Cx::new();

	::TemplateCore::Render::Fn(view! {
		(Unescaped::new_unchecked(Text))
	})
}

use bbtree::unsync::BBTreeMap;

use topcoat::{
	context::Cx,
	view::{Unescaped, View, view},
};

use crate::{
	Model::{Catalog},
	Text,
};
