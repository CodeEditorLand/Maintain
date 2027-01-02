//! # Manual::Render::Presets: one Manual page renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Presets` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

/// Render the route-preset reference.
pub fn Fn(Catalog: &Catalog) -> Result<String, String> {
	let mut Values = Common_Page_Values("Route presets", "", "");

	Values.insert(
		String::from("Lead"),

		format!(
			"All **{}** route presets. A profile selects one preset; the preset fixes the five route dimensions. The profiles column lists every profile that selects the preset.",

			Catalog.Presets.len()
		),
	);

	Values.insert(
		String::from("Summary"),
		format!("All {} route presets.", Catalog.Presets.len()),
	);

	let mut Rows: Vec<Vec<String>> = Vec::new();

	for Preset in &Catalog.Presets {
		Rows.push(vec![
			Code(&Preset.Name),
			Code(&Preset.Dimensions.Shell),
			Code(&Preset.Dimensions.Workbench),
			Code(&Preset.Dimensions.ExtensionHost),
			Code(&Preset.Dimensions.Transport),
			Code(&Preset.Dimensions.Compile),
			Join_Profile_Links("", &Preset.Profiles),
		]);
	}

	let Presets_Table = Block(Table(
		&[
			"Preset",
			"Shell",
			"Workbench",
			"Extension host",
			"Transport",
			"Compile",
			"Profiles",
		],
		Rows,
	));

	Values.insert(String::from("PresetsTable"), Presets_Table.clone());

	Values.insert(String::from("Tables"), Presets_Table);

	let mut Related: Vec<String> = vec![
		String::from("- [Build manual index](README.md)"),
		String::from("- [All build profiles](Profiles/README.md)"),
		String::from("- [All flavors](Flavors/README.md)"),
		String::from("- [All shell variants](Shells/README.md)"),
		String::new(),
	];

	Related.extend(Related_Docs(""));

	Values.insert(String::from("Related"), Block(Related));

	Render_Template(Catalog, "Presets", Values)
}


use crate::Model::{Catalog};

use super::Common_Page_Values::Fn as Common_Page_Values;
use super::Block::Fn as Block;
use super::Render_Template::Fn as Render_Template;
use super::Related_Docs::Fn as Related_Docs;
use super::Join_Profile_Links::Fn as Join_Profile_Links;
use super::Table::Fn as Table;
use super::Code::Fn as Code;
