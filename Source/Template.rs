//! # Template: the Element index card for Maintain
//!
//! ## Contract
//!
//! - `Emoji = "💪🏻"`: the emoji the index card leads with.
//! - `Template(Model:&Model) -> impl View + use<'_>`: render the card `Emoji
//!   [**<Name>**](<URL>)` from the model through Topcoat's `view!`.
//! - `MUST` take the name and link from the model rather than literals
//!   (mechanism: `Model.Name` and `Model.URL` are interpolated into the view).
//! - Refuses a second card: the exported `Template` function is the only entry
//!   (mechanism: only one `pub fn Template` exists).
//!
//! ## Limits
//!
//! - Does not write `Land/Element/README.md`; `Grammar::Template!` collects
//!   this card and the caller writes the index.
//! - Does not validate the model's URL or escaping beyond Topcoat's own
//!   interpolation rules.
//!
//! External contract: `Grammar::Template!` emits `Emoji` and `Template`
//! calls by those names.

/// The emoji this Element's index card leads with.
pub const Emoji: &str = "💪🏻";

/// Render this Element's index card.
pub fn Template(Model: &Model) -> impl View + use<'_> {

	let cx = Cx::new();

	view! {
		(Emoji) " [**" (Model.Name.clone()) "**](" (Model.URL.clone()) ")"
	}
}

use topcoat::{
	context::Cx,
	view::{View, view},
};

use ::TemplateCore::Model::TemplateCoreModelRow as Model;
