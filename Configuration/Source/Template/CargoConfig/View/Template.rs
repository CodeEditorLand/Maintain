//! # Template::CargoConfig::View::Template: render the composed Cargo config through Topcoat

/// Render the composed Cargo config through Topcoat.
pub fn Fn(Text:String) -> impl View + use<> {

	let cx = Cx::new();

	view! {
		(Unescaped::new_unchecked(Text))
	}
}

use topcoat::{
	context::Cx,
	view::{Unescaped, View, view},
};
