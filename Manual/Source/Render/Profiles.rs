//! # Manual::Render::Profiles: one Manual page renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Profiles` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

/// Render the profile index.
pub fn Fn(Catalog: &Catalog) -> Result<String, String> {
	let Icon =
		Icon_Image(Catalog, "default", "../Assets/Icons", "Build profiles", 96);

	let mut Values = Common_Page_Values("Build profiles", &Icon, "../");

	Values.insert(
		String::from("Lead"),

		format!(
			"Every reachable build profile (**{}**): each base route profile and its separate `-reactor` variation. Select one with `Maintain Build --Profile <name>` or a generated `cargo land-<name>` alias.",

			Catalog.Profiles.len()
		),
	);

	Values.insert(
		String::from("Note"),

		String::from(
			"A profile-only build uses the resolved profile environment. The shell's default flavor list is applied when you build through `--Variant` without `--Flavor`.",
		),
	);

	Values.insert(
		String::from("Summary"),
		format!("All {} reachable build profiles.", Catalog.Profiles.len()),
	);

	let mut Rows: Vec<Vec<String>> = Vec::new();

	for Profile in &Catalog.Profiles {
		Rows.push(vec![
			Icon_Image(
				Catalog,
				&Profile.IconKey,
				"../Assets/Icons",
				&format!("{} icon", Profile.Name),
				28,
			),
			Profile_Link("../", &Profile.Name),
			Code_Or_Dash(&Profile.Preset),
			Code_Or_Dash(&Profile.Variant),
			Join_Flavor_Plain(&Profile.DefaultFlavor),
			Icon_Label(Catalog, &Profile.IconKey),
			Code_Or_Dash(&Profile.CargoProfile),
		]);
	}

	let Profiles_Table = Block(Table(
		&[
			"",
			"Profile",
			"Preset",
			"Shell variant",
			"Shell default flavor",
			"Icon",
			"Cargo",
		],
		Rows,
	));

	Values.insert(String::from("ProfilesTable"), Profiles_Table.clone());

	Values.insert(String::from("Tables"), Profiles_Table);

	Values.insert(String::from("Related"), Block(Related_Docs("../")));

	Render_Template(Catalog, "Profiles", Values)
}


use crate::Model::{Catalog};

use super::Common_Page_Values::Fn as Common_Page_Values;
use super::Block::Fn as Block;
use super::Render_Template::Fn as Render_Template;
use super::Related_Docs::Fn as Related_Docs;
use super::Join_Flavor_Plain::Fn as Join_Flavor_Plain;
use super::Profile_Link::Fn as Profile_Link;
use super::Icon_Label::Fn as Icon_Label;
use super::Icon_Image::Fn as Icon_Image;
use super::Table::Fn as Table;
use super::Code_Or_Dash::Fn as Code_Or_Dash;
