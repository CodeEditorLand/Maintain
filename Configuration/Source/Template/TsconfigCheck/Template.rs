//! # Template::TsconfigCheck::Template: render the substituted config through Topcoat

/// Render the substituted config through Topcoat.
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
