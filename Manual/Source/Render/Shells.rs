//! # Manual::Render::Shells: one Manual page renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Shells` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

/// Render the shell index.
pub fn Fn(Catalog: &Catalog) -> Result<String, String> {
	let Icon =
		Icon_Image(Catalog, "default", "../Assets/Icons", "Shell variants", 96);

	let mut Values = Common_Page_Values("Shell variants", &Icon, "../");

	Values.insert(
		String::from("Lead"),

		format!(
			"Every shell variant (**{}**). A shell selects the workbench entry and the default flavor list; a profile's Route record may still override the effective `Variant`, `Pack` and `Boot`.",

			Catalog.Shells.len()
		),
	);

	Values.insert(
		String::from("Summary"),
		format!("All {} shell variants.", Catalog.Shells.len()),
	);

	let mut Rows: Vec<Vec<String>> = Vec::new();

	for Shell in &Catalog.Shells {
		Rows.push(vec![
			Icon_Image(
				Catalog,
				&Shell.IconKey,
				"../Assets/Icons",
				&format!("{} icon", Shell.Name),
				28,
			),
			Shell_Link("../", &Shell.Name),
			Join_Flavor_Plain(&Shell.DefaultFlavor),
			Code_Or_Dash(&Shell.WorkbenchEntry),
			format!(
				"`{}` / `{}`",
				Shell.Pack,
				if Shell.Boot { "true" } else { "false" }
			),
			Shell.Profiles.len().to_string(),
		]);
	}

	let Shells_Table = Block(Table(
		&[
			"",
			"Shell",
			"Default flavor",
			"Workbench entry",
			"Pack / Boot",
			"Profiles",
		],
		Rows,
	));

	Values.insert(String::from("ShellsTable"), Shells_Table.clone());

	Values.insert(String::from("Tables"), Shells_Table);

	Values.insert(String::from("Related"), Block(Related_Docs("../")));

	Render_Template(Catalog, "Shells", Values)
}


use crate::Model::{Catalog};

use super::Common_Page_Values::Fn as Common_Page_Values;
use super::Block::Fn as Block;
use super::Render_Template::Fn as Render_Template;
use super::Related_Docs::Fn as Related_Docs;
use super::Join_Flavor_Plain::Fn as Join_Flavor_Plain;
use super::Shell_Link::Fn as Shell_Link;
use super::Icon_Image::Fn as Icon_Image;
use super::Table::Fn as Table;
use super::Code_Or_Dash::Fn as Code_Or_Dash;
