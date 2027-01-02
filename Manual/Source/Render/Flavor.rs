//! # Manual::Render::Flavor: one Manual page renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Flavor` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

/// Render one flavor page.
pub fn Fn(Catalog: &Catalog, Flavor: &Flavor) -> Result<String, String> {
	let Title = format!("`{}` flavor", Flavor.Name);

	let Icon = Icon_Image(
		Catalog,
		&Flavor.IconKey,
		"../Assets/Icons",
		&format!("{} icon", Flavor.Name),
		128,
	);

	let mut Values = Common_Page_Values(&Title, &Icon, "../");

	let Overlay = match Flavor.Overlay.as_deref() {
		Some(File) => Code(File),

		None => String::from("none (no overlay)"),
	};

	let Lead = format!(
		"**Overlay:** {} · **Icon:** {} · **Default for shells:** {}",
		Overlay,
		Icon_Label(Catalog, &Flavor.IconKey),
		Join_Shell_Links("../", &Flavor.DefaultForShells)
	);

	Values.insert(String::from("Lead"), Lead);

	Values.insert(String::from("Summary"), Flavor.Summary.clone());

	for (Key, Value) in [
		("Flavor", Flavor.Name.clone()),
		("FlavorCode", Code(&Flavor.Name)),
		("Overlay", Overlay),
		("OverlayFile", Flavor.Overlay.clone().unwrap_or_default()),
		("IconKey", Flavor.IconKey.clone()),
		("IconLabel", Icon_Label(Catalog, &Flavor.IconKey)),
		("DefaultShells", Join_Shell_Links("../", &Flavor.DefaultForShells)),
		("DefaultShellsCount", Flavor.DefaultForShells.len().to_string()),
		("ProfilesCount", Flavor.Profiles.len().to_string()),
	] {
		Values.insert(Key.to_string(), Value);
	}

	let Overlay_Values = if Flavor.OverlayValues.is_empty() {
		String::from(
			"No `.env.Land.*` overlay file is applied. The base environment and the shell's default flavors decide the result.",
		)
	} else {
		let mut Rows: Vec<Vec<String>> = Vec::new();

		for (Key, Value) in &Flavor.OverlayValues {
			Rows.push(vec![Code(Key), Code_Or_Dash(Value)]);
		}

		Block(Table(&["Overlay key", "Value"], Rows))
	};

	let Routing_Tiers = Block(Environment_Table(
		&Flavor.Environment,
		&Tier_Keys(&Flavor.Environment),
	));

	Values.insert(String::from("OverlayValues"), Overlay_Values.clone());

	Values.insert(String::from("RoutingTiersTable"), Routing_Tiers.clone());

	Values.insert(
		String::from("Tables"),
		format!("{Overlay_Values}\n\n{Routing_Tiers}"),
	);

	let Reactor_Compatibility = match Flavor.Name.as_str() {
		"Reactor" => {
			String::from(
				"This is the Reactor feature overlay itself. Every authored route profile has a separate `-reactor` generated build that adds `ReactorBackend`; this overlay remains available for explicit flavor composition with Default, RustOnly, NodeFirst, Full, Bundled, Embedded and Minimal. The resolved icon is **Reactor** (`reactor`) while the base tier and packaging behavior stay unchanged. See [Reactor and Proactor cores](../Reactor.md) for the full compatibility matrix.",
			)
		},

		"Default" => {
			String::from(
				"The base Default build stays unchanged and keeps its Default icon. Its generated `-reactor` variation adds `ReactorBackend` and resolves **Reactor** (`reactor`) without changing the base tier routing; for explicit flavor composition use `--Flavor Reactor`. See [Reactor and Proactor cores](../Reactor.md).",
			)
		},

		Name => {
			format!(
				"`Reactor` is orthogonal to `{Name}`. Every generated route profile that uses `{Name}` has a base build and a separate `-reactor` variation; the variation adds `ReactorBackend` and resolves **Reactor** (`reactor`) while keeping the `{Name}` tier or packaging behavior. For explicit flavor composition, layer it as `{Name}+Reactor` (for example `--Flavor {Name}+Reactor`). See [Reactor and Proactor cores](../Reactor.md)."
			)
		},
	};

	Values.insert(String::from("ReactorCompatibility"), Reactor_Compatibility);

	let (Select_Commands, Select_Note) = if Flavor.Overlay.is_none() {
		(
			Block(Code_Block(&[
				"# No explicit flavor",
				"Maintain Build --Variant Browser",
				"",
				"# Profile-only build: the shell's default flavor list applies",
				"Maintain Build --Profile web-browser",
			])),
			String::from(
				"`Default` is not a flag. Omit `--Flavor`, or choose a shell whose default flavor list is empty. The shell pages list which shells default to no overlay.",
			),
		)
	} else {
		let Name = Flavor.Name.as_str();

		if Name == "Reactor" {
			(
				Block(Code_Block(&[
					"# Rust-native tier flavor plus the Reactor feature overlay",
					"Maintain Build --Variant Mountain --Flavor RustOnly+Reactor --Profile debug-mountain",
					"",
					"# Hybrid bundled workbench with the Reactor core enabled",
					"Maintain Build --Variant Bundled/Workbench --Flavor Full+Reactor+Bundled --Profile debug-bundled",
					"",
					"# Equivalent direct Cargo feature opt-in (icon still resolves to Reactor)",
					"Maintain Build --Profile debug-bundled --Env CargoFeatures=ReactorBackend",
					"",
					"# Render the Reactor icon set on its own",
					"Maintain Icon --Flavor Reactor",
				])),
				String::from(
					"`Reactor` is a feature overlay, not a tier flavor. It can be combined with `RustOnly`, `NodeFirst`, `Full` and `Bundled`. It enables `ReactorBackend` (all declared `Reactor*` gates, including the `ReactorBuild` build-script lane). `LAND_REACTOR_BUILD=1` is a separate cache/timing switch and does not turn on the gated runtime by itself.",
				),
			)
		} else {
			(
				Block(Code_Block_Owned(vec![
					format!("Maintain Build --Flavor {Name}"),
					format!(
						"Maintain Build --Variant Mountain --Flavor {Name}"
					),
					format!(
						"Maintain Build --Variant Electron --Flavor {Name}"
					),
					String::new(),
					String::from("# Combine a tier flavor with Bundled"),
					String::from(
						"Maintain Build --Variant Bundled/Workbench --Flavor Full+Bundled",
					),
				])),
				match matches!(Name, "RustOnly" | "NodeFirst" | "Full") {
					true => {
						String::from(
							"`RustOnly`, `NodeFirst` and `Full` are mutually exclusive. `Bundled` is a packaging overlay and can be combined with one of them.",
						)
					},

					false => String::new(),
				},
			)
		}
	};

	Values.insert(String::from("SelectCommands"), Select_Commands);

	Values.insert(String::from("SelectNote"), Select_Note);

	Values.insert(String::from("OperatingBehavior"), Flavor_Behavior(Flavor));

	let Default_Shell_List = if Flavor.DefaultForShells.is_empty() {
		String::from("No current shell defaults to this flavor.")
	} else {
		Block(
			Flavor
				.DefaultForShells
				.iter()
				.map(|Shell| {
					format!(
						"- [{}](../Shells/{}.md)",
						Shell,
						Paths::Shell_Slug(Shell)
					)
				})
				.collect(),
		)
	};

	Values.insert(String::from("DefaultShellList"), Default_Shell_List);

	let Profiles_Using = if Flavor.Profiles.is_empty() {
		String::from(
			"No current profile's shell default flavor includes this flavor. A profile-only build still uses the resolved profile environment.",
		)
	} else {
		Block(
			Flavor
				.Profiles
				.iter()
				.map(|Profile| {
					format!("- [{}](../Profiles/{}.md)", Profile, Profile)
				})
				.collect(),
		)
	};

	Values.insert(String::from("ProfilesUsingFlavor"), Profiles_Using);

	let mut Related: Vec<String> = vec![
		String::from("- [Build manual index](../README.md)"),
		String::from("- [All flavors](README.md)"),
		String::from("- [All build profiles](../Profiles/README.md)"),
		String::from("- [All shell variants](../Shells/README.md)"),
		String::new(),
	];

	Related.extend(Related_Docs("../"));

	Values.insert(String::from("Related"), Block(Related));

	Render_Template(Catalog, &format!("Flavors/{}", Flavor.Name), Values)
}


use crate::{
	Model::{Catalog, Flavor},
	Paths,
};

use super::Common_Page_Values::Fn as Common_Page_Values;
use super::Block::Fn as Block;
use super::Render_Template::Fn as Render_Template;
use super::Related_Docs::Fn as Related_Docs;
use super::Flavor_Behavior::Fn as Flavor_Behavior;
use super::Environment_Table::Fn as Environment_Table;
use super::Tier_Keys::Fn as Tier_Keys;
use super::Join_Shell_Links::Fn as Join_Shell_Links;
use super::Icon_Label::Fn as Icon_Label;
use super::Icon_Image::Fn as Icon_Image;
use super::Table::Fn as Table;
use super::Code_Block::Fn as Code_Block;
use super::Code_Block_Owned::Fn as Code_Block_Owned;
use super::Code::Fn as Code;
use super::Code_Or_Dash::Fn as Code_Or_Dash;
