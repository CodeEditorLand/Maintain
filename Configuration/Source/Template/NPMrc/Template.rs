//! # Template::NPMrc::Template: render the canonical `.npmrc` as one Topcoat view

/// Render the canonical `.npmrc` as one Topcoat view.
pub fn Fn() -> impl View + use<> {

	let cx = Cx::new();

	let Rendered:Vec<String> = super::Lines::Fn()
		.into_iter()
		.map(|Each| format!("{Each}\n"))
		.collect();

	view! {
		for Line in Rendered {
			(Unescaped::new_unchecked(Line))
		}
	}
}

use topcoat::{
	context::Cx,
	view::{Unescaped, View, view},
};
