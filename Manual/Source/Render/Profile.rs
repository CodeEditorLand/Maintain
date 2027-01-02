//! # Manual::Render::Profile: one Manual page renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Profile` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

/// Render one profile page.
pub fn Fn(Catalog: &Catalog, Profile: &Profile) -> Result<String, String> {
	let Title = format!("`{}` build profile", Profile.Name);

	let Icon = Icon_Image(
		Catalog,
		&Profile.IconKey,
		"../Assets/Icons",
		&format!("{} icon", Profile.Name),
		128,
	);

	let mut Values = Common_Page_Values(&Title, &Icon, "../");

	let Lead = format!(
		"**Profile:** `{}` · **Preset:** {} · **Shell variant:** {} · **Shell default flavor:** {} · **Icon:** {}",
		Profile.Name,
		Preset_Link("../"),
		Shell_Link("../", &Profile.Variant),
		Join_Flavor_Links("../", &Profile.DefaultFlavor),
		Icon_Label(Catalog, &Profile.IconKey)
	);

	Values.insert(String::from("Lead"), Lead);

	Values.insert(
		String::from("Summary"),

		format!(
			"`{}` is the **{}** route profile with shell variant `{}`, shell default flavor {}, and icon **{}**.",

			Profile.Name,

			Profile.Preset,

			Profile.Variant,

			Join_Flavor_Plain(&Profile.DefaultFlavor),

			Icon_Label(Catalog, &Profile.IconKey)
		),
	);

	for (Key, Value) in [
		("Profile", Profile.Name.clone()),
		("ProfileCode", Code(&Profile.Name)),
		("Preset", Profile.Preset.clone()),
		("PresetCode", Code(&Profile.Preset)),
		("PresetLink", Preset_Link("../")),
		("Variant", Profile.Variant.clone()),
		("VariantCode", Code(&Profile.Variant)),
		("ShellLink", Shell_Link("../", &Profile.Variant)),
		("IconKey", Profile.IconKey.clone()),
		("IconLabel", Icon_Label(Catalog, &Profile.IconKey)),
		("DefaultFlavor", Join_Flavor_Plain(&Profile.DefaultFlavor)),
		(
			"DefaultFlavorLinks",
			Join_Flavor_Links("../", &Profile.DefaultFlavor),
		),
		("CargoProfile", Profile.CargoProfile.clone()),
		("CargoProfileCode", Code_Or_Dash(&Profile.CargoProfile)),
		("CargoFeatures", Join_Features(&Profile.Features)),
		(Common::Domain::Route::Environment::Route, Profile.LandRoute.clone()),
		("LandRouteCode", Code_Or_Dash(&Profile.LandRoute)),
		("Product", Profile.Rest.clone()),
		("ProductCode", Code_Or_Dash(&Profile.Rest)),
		("Pack", Profile.Pack.clone()),
		("PackCode", Code_Or_Dash(&Profile.Pack)),
		(
			"Boot",
			if Profile.Boot {
				String::from("true")
			} else {
				String::from("false")
			},
		),
		("BootCode", Code(if Profile.Boot { "true" } else { "false" })),
	] {
		Values.insert(Key.to_string(), Value);
	}

	let At_A_Glance = Block(Table(
		&["Property", "Value"],
		vec![
			vec![String::from("Profile"), Code(&Profile.Name)],
			vec![String::from("Route preset"), Preset_Link("../")],
			vec![
				String::from(Common::Domain::Route::Environment::Route),
				Code_Or_Dash(&Profile.LandRoute),
			],
			vec![
				String::from("Shell variant"),
				Shell_Link("../", &Profile.Variant),
			],
			vec![
				String::from("Shell default flavor (via --Variant)"),
				Join_Flavor_Links("../", &Profile.DefaultFlavor),
			],
			vec![
				String::from("Icon variant"),
				format!(
					"{} (`{}`)",
					Icon_Label(Catalog, &Profile.IconKey),
					Profile.IconKey
				),
			],
			vec![
				String::from("Cargo profile"),
				Code_Or_Dash(&Profile.CargoProfile),
			],
			vec![
				String::from("Cargo features"),
				Join_Features(&Profile.Features),
			],
			vec![String::from("Pack"), Code_Or_Dash(&Profile.Pack)],
			vec![
				String::from("Boot"),
				Code(if Profile.Boot { "true" } else { "false" }),
			],
			vec![String::from("Rest product"), Code_Or_Dash(&Profile.Rest)],
		],
	));

	let Dimensions = Block(Dimensions_Table(&Profile.Dimensions));

	let Routing_Tiers = Block(Environment_Table(
		&Profile.Environment,
		&Tier_Keys(&Profile.Environment),
	));

	let Build_Switches = Block(Environment_Table(
		&Profile.Environment,
		&Build_Switch_Keys(&Profile.Environment),
	));

	Values.insert(String::from("AtAGlanceTable"), At_A_Glance.clone());

	Values.insert(String::from("DimensionsTable"), Dimensions.clone());

	Values.insert(String::from("RoutingTiersTable"), Routing_Tiers.clone());

	Values.insert(String::from("BuildSwitchesTable"), Build_Switches.clone());

	Values.insert(
		String::from("Tables"),
		[At_A_Glance, Dimensions, Routing_Tiers, Build_Switches].join("\n\n"),
	);

	Values.insert(
		String::from("OperatingConditions"),
		Describe_Profile(Catalog, Profile).join("\n\n"),
	);

	Values.insert(
		String::from("BuildCommands"),
		Block(Code_Block_Owned(vec![
			String::from("# Full route-profile build"),
			format!("Maintain Build --Profile {}", Profile.Name),
			String::new(),
			String::from("# Inspect the resolved route without building"),
			format!("Maintain Build ShowProfile {}", Profile.Name),
			String::new(),
			String::from(
				"# Cargo-only build alias (Rust target only; no Tauri packaging)",
			),
			format!("cargo land-{}", Profile.Name),
			String::new(),
			String::from("# Cargo-only check alias"),
			format!("cargo land-check-{}", Profile.Name),
		])),
	);

	Values.insert(String::from("Launch"), Launch_Profile(Profile).join("\n\n"));

	let mut Related: Vec<String> = vec![
		String::from("- [Build manual index](../README.md)"),
		String::from("- [All build profiles](README.md)"),
		String::from("- [Route presets](../Presets.md)"),
		format!(
			"- [Shell: {}](../Shells/{}.md)",
			Profile.Variant,
			Paths::Shell_Slug(&Profile.Variant)
		),
	];

	for Flavor in &Profile.DefaultFlavor {
		Related
			.push(format!("- [Flavor: {}](../Flavors/{}.md)", Flavor, Flavor));
	}

	if Profile.DefaultFlavor.is_empty() {
		Related
			.push(String::from("- [Flavor: Default](../Flavors/Default.md)"));
	}

	Related.push(String::new());

	Related.extend(Related_Docs("../"));

	Values.insert(String::from("Related"), Block(Related));

	Render_Template(Catalog, &format!("Profiles/{}", Profile.Name), Values)
}


use crate::{
	Model::{Catalog, Profile},
	Paths,
};

use super::Common_Page_Values::Fn as Common_Page_Values;
use super::Block::Fn as Block;
use super::Render_Template::Fn as Render_Template;
use super::Related_Docs::Fn as Related_Docs;
use super::Dimensions_Table::Fn as Dimensions_Table;
use super::Describe_Profile::Fn as Describe_Profile;
use super::Launch_Profile::Fn as Launch_Profile;
use super::Environment_Table::Fn as Environment_Table;
use super::Tier_Keys::Fn as Tier_Keys;
use super::Build_Switch_Keys::Fn as Build_Switch_Keys;
use super::Join_Features::Fn as Join_Features;
use super::Join_Flavor_Plain::Fn as Join_Flavor_Plain;
use super::Join_Flavor_Links::Fn as Join_Flavor_Links;
use super::Shell_Link::Fn as Shell_Link;
use super::Preset_Link::Fn as Preset_Link;
use super::Icon_Label::Fn as Icon_Label;
use super::Icon_Image::Fn as Icon_Image;
use super::Table::Fn as Table;
use super::Code_Block_Owned::Fn as Code_Block_Owned;
use super::Code::Fn as Code;
use super::Code_Or_Dash::Fn as Code_Or_Dash;
