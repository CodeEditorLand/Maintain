//! # Manual::Render::Shell: one Manual page renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Shell` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

/// Render one shell page.
pub fn Fn(Catalog: &Catalog, Shell: &Shell) -> Result<String, String> {
	let Title = format!("`{}` shell", Shell.Name);

	let Icon = Icon_Image(
		Catalog,
		&Shell.IconKey,
		"../Assets/Icons",
		&format!("{} icon", Shell.Name),
		128,
	);

	let mut Values = Common_Page_Values(&Title, &Icon, "../");

	let Lead = format!(
		"**Default flavor:** {} · **Icon:** {} · **Shell page:** {} · **Workbench entry:** {}",
		Join_Flavor_Links("../", &Shell.DefaultFlavor),
		Icon_Label(Catalog, &Shell.IconKey),
		Code_Or_Dash(&Shell.ShellPage),
		Code_Or_Dash(&Shell.WorkbenchEntry)
	);

	Values.insert(String::from("Lead"), Lead);

	Values.insert(String::from("Summary"), Shell.Summary.clone());

	for (Key, Value) in [
		("Shell", Shell.Name.clone()),
		("ShellCode", Code(&Shell.Name)),
		("Slug", Shell.Slug.clone()),
		("SlugCode", Code(&Shell.Slug)),
		("IconKey", Shell.IconKey.clone()),
		("IconLabel", Icon_Label(Catalog, &Shell.IconKey)),
		("DefaultFlavor", Join_Flavor_Plain(&Shell.DefaultFlavor)),
		("DefaultFlavorLinks", Join_Flavor_Links("../", &Shell.DefaultFlavor)),
		("ShellPage", Shell.ShellPage.clone()),
		("ShellPageCode", Code_Or_Dash(&Shell.ShellPage)),
		("WorkbenchEntry", Shell.WorkbenchEntry.clone()),
		("WorkbenchEntryCode", Code_Or_Dash(&Shell.WorkbenchEntry)),
		("Pack", Shell.Pack.clone()),
		("PackCode", Code_Or_Dash(&Shell.Pack)),
		(
			"Boot",
			if Shell.Boot {
				String::from("true")
			} else {
				String::from("false")
			},
		),
		("BootCode", Code(if Shell.Boot { "true" } else { "false" })),
		(Common::Domain::Route::Environment::Route, Shell.LandRoute.clone()),
		("LandRouteCode", Code_Or_Dash(&Shell.LandRoute)),
		("ProfilesCount", Shell.Profiles.len().to_string()),
	] {
		Values.insert(Key.to_string(), Value);
	}

	let At_A_Glance = Block(Table(
		&["Property", "Value"],
		vec![
			vec![String::from("Shell"), Code(&Shell.Name)],
			vec![String::from("Slug"), Code(&Shell.Slug)],
			vec![
				String::from("Default flavor"),
				Join_Flavor_Links("../", &Shell.DefaultFlavor),
			],
			vec![
				String::from("Icon variant"),
				format!(
					"{} (`{}`)",
					Icon_Label(Catalog, &Shell.IconKey),
					Shell.IconKey
				),
			],
			vec![String::from("Shell page"), Code_Or_Dash(&Shell.ShellPage)],
			vec![
				String::from("Workbench entry"),
				Code_Or_Dash(&Shell.WorkbenchEntry),
			],
			vec![String::from("Pack"), Code_Or_Dash(&Shell.Pack)],
			vec![
				String::from("Boot"),
				Code(if Shell.Boot { "true" } else { "false" }),
			],
			vec![
				String::from(Common::Domain::Route::Environment::Route),
				Code_Or_Dash(&Shell.LandRoute),
			],
		],
	));

	let Routing_Tiers = Block(Environment_Table(
		&Shell.Environment,
		&Tier_Keys(&Shell.Environment),
	));

	Values.insert(String::from("AtAGlanceTable"), At_A_Glance.clone());

	Values.insert(String::from("RoutingTiersTable"), Routing_Tiers.clone());

	Values.insert(
		String::from("Tables"),
		format!("{At_A_Glance}\n\n{Routing_Tiers}"),
	);

	Values.insert(
		String::from("OperatingBehavior"),
		Describe_Shell(Shell).join("\n\n"),
	);

	Values.insert(
		String::from("BuildCommands"),
		Block(Code_Block_Owned(vec![
			format!("Maintain Build --Variant {}", Shell.Name),
			format!(
				"Maintain Build --Variant {} --Flavor RustOnly",
				Shell.Name
			),
			format!(
				"Maintain Build --Variant {} --Flavor NodeFirst",
				Shell.Name
			),
			format!("Maintain Build --Variant {} --Flavor Full", Shell.Name),
			format!(
				"Maintain Build --Variant {} --Flavor Full+Bundled",
				Shell.Name
			),
			String::from("Maintain Build --Profile debug-mountain"),
		])),
	);

	let Profiles_Using = if Shell.Profiles.is_empty() {
		String::from(
			"No current route profile selects this shell variant directly; use `--Variant` to select it explicitly.",
		)
	} else {
		Block(
			Shell
				.Profiles
				.iter()
				.map(|Profile| {
					format!("- [{}](../Profiles/{}.md)", Profile, Profile)
				})
				.collect(),
		)
	};

	Values.insert(String::from("ProfilesUsingShell"), Profiles_Using);

	let mut Related: Vec<String> = vec![
		String::from("- [Build manual index](../README.md)"),
		String::from("- [All shell variants](README.md)"),
		String::from("- [All build profiles](../Profiles/README.md)"),
		String::from("- [All flavors](../Flavors/README.md)"),
		String::new(),
	];

	Related.extend(Related_Docs("../"));

	Values.insert(String::from("Related"), Block(Related));

	Render_Template(Catalog, &format!("Shells/{}", Shell.Slug), Values)
}


use crate::Model::{Catalog, Shell};

use super::Common_Page_Values::Fn as Common_Page_Values;
use super::Block::Fn as Block;
use super::Render_Template::Fn as Render_Template;
use super::Related_Docs::Fn as Related_Docs;
use super::Describe_Shell::Fn as Describe_Shell;
use super::Environment_Table::Fn as Environment_Table;
use super::Tier_Keys::Fn as Tier_Keys;
use super::Join_Flavor_Plain::Fn as Join_Flavor_Plain;
use super::Join_Flavor_Links::Fn as Join_Flavor_Links;
use super::Icon_Label::Fn as Icon_Label;
use super::Icon_Image::Fn as Icon_Image;
use super::Table::Fn as Table;
use super::Code_Block_Owned::Fn as Code_Block_Owned;
use super::Code::Fn as Code;
use super::Code_Or_Dash::Fn as Code_Or_Dash;
