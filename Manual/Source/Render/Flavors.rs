//! # Manual::Render::Flavors: one Manual page renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Flavors` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

/// Render the flavor index.
pub fn Fn(Catalog: &Catalog) -> Result<String, String> {
	let Icon = Icon_Image(Catalog, "default", "../Assets/Icons", "Flavors", 96);

	let mut Values = Common_Page_Values("Flavors", &Icon, "../");

	Values.insert(
		String::from("Lead"),

		format!(
			"Every flavor entry (**{}**). The overlays are selected with `--Flavor`; `Default` means no overlay is applied. Tier routing, packaging and the opt-in Reactor feature overlay are listed below.",

			Catalog.Flavors.len()
		),
	);

	Values.insert(
		String::from("Summary"),
		format!("All {} flavor entries.", Catalog.Flavors.len()),
	);

	let mut Rows: Vec<Vec<String>> = Vec::new();

	for Flavor in &Catalog.Flavors {
		Rows.push(vec![
			Icon_Image(
				Catalog,
				&Flavor.IconKey,
				"../Assets/Icons",
				&format!("{} icon", Flavor.Name),
				28,
			),
			Flavor_Link("../", &Flavor.Name),
			Flavor
				.Overlay
				.as_deref()
				.map(Code)
				.unwrap_or_else(|| String::from("-")),
			Flavor.Summary.clone(),
			Flavor.DefaultForShells.len().to_string(),
			Flavor.Profiles.len().to_string(),
		]);
	}

	let Flavors_Table = Block(Table(
		&[
			"",
			"Flavor",
			"Overlay",
			"Role",
			"Default shells",
			"Default profiles",
		],
		Rows,
	));

	Values.insert(String::from("FlavorsTable"), Flavors_Table.clone());

	Values.insert(String::from("Tables"), Flavors_Table);

	Values.insert(String::from("Related"), Block(Related_Docs("../")));

	Render_Template(Catalog, "Flavors", Values)
}


use crate::Model::{Catalog};

use super::Common_Page_Values::Fn as Common_Page_Values;
use super::Block::Fn as Block;
use super::Render_Template::Fn as Render_Template;
use super::Related_Docs::Fn as Related_Docs;
use super::Flavor_Link::Fn as Flavor_Link;
use super::Icon_Image::Fn as Icon_Image;
use super::Table::Fn as Table;
use super::Code::Fn as Code;
