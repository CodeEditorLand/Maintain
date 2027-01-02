//! # Manual::Render::Reactor: one Manual page renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Reactor` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

/// Render the Reactor and Proactor core reference.
pub fn Fn(Catalog: &Catalog) -> Result<String, String> {
	let Icon =
		Icon_Image(Catalog, "reactor", "Assets/Icons", "Reactor icon", 128);

	let mut Values =
		Common_Page_Values("Reactor and Proactor cores", &Icon, "");

	let Reactor_Icon = Catalog.Icons.iter().find(|Each| Each.Key == "reactor");

	let Accent = Reactor_Icon
		.map(|Each| Code(&Each.Accent))
		.unwrap_or_else(|| Code("#06B6D4"));

	let Source = Reactor_Icon
		.map(|Each| Code(&Each.Source))
		.unwrap_or_else(|| Code("Element/Mountain/app-icon-reactor.svg"));

	let Overlay = Catalog
		.Flavors
		.iter()
		.find(|Each| Each.Name == "Reactor")
		.and_then(|Each| Each.Overlay.as_deref())
		.map(Code)
		.unwrap_or_else(|| Code(".env.Land.Reactor"));

	Values.insert(
		String::from("Lead"),

		String::from(
			"The **Reactor** and **Proactor** cores are Land's Rust execution layer. They live in `Substrate/Reactor` and the `Reactor*`-gated Mountain integration. Every authored route profile generates two separate builds: the base profile and a `-reactor` variation. Both compose the same unified `FeatureCore`; the `-reactor` variation adds `ReactorBackend` on top of the core. The base builds keep their original icons; the Reactor variations compile the Reactor and Proactor cores and share one Reactor build identity and icon.",
		),
	);

	Values.insert(
		String::from("Summary"),

		format!(
			"The Reactor variation resolves **{}** (`reactor`) with accent {Accent}, generated from {Source}. Each `-reactor` generated profile publishes `CargoFeatures=FeatureCore,ReactorBackend` and `IconVariant=reactor`; its own aliases pass `FeatureCore,ReactorBackend` in `--features` and `pairings.toml` records the pairing. Base profiles remain non-Reactor while composing the same `FeatureCore`. The {Overlay} overlay remains available for explicit flavor composition.",

			Icon_Label(Catalog, "reactor"),
		),
	);

	Values.insert(String::from("ReactorAccent"), Accent);

	Values.insert(String::from("ReactorOverlay"), Overlay);

	Values
		.insert(String::from("ReactorFlavorLink"), Flavor_Link("", "Reactor"));

	let Legend_Row = vec![
		Icon_Image(Catalog, "reactor", "Assets/Icons", "Reactor icon", 48),
		Code("reactor"),
		Icon_Label(Catalog, "reactor"),
		Code(&Reactor_Icon.map(|Each| Each.Accent.clone()).unwrap_or_default()),
		Code(&Reactor_Icon.map(|Each| Each.Source.clone()).unwrap_or_default()),
		Link("icon.png", "Assets/Icons/reactor/icon.png"),
	];

	Values.insert(
		String::from("ReactorIconLegend"),
		Block(Table(
			&["", "Key", "Label", "Accent", "Source", "Asset"],
			vec![Legend_Row],
		)),
	);

	let Compatibility_Rows: Vec<Vec<String>> = vec![
		vec![
			String::from("Default"),
			String::from("Default (no overlay)"),
			Code("web-browser"),
			Code("web-browser-reactor"),
			Code("reactor"),
		],
		vec![
			String::from("RustOnly"),
			Code("--Flavor RustOnly"),
			Code("debug-mountain"),
			Code("debug-mountain-reactor"),
			Code("reactor"),
		],
		vec![
			String::from("NodeFirst"),
			Code("--Flavor NodeFirst"),
			Code("debug-server-node"),
			Code("debug-server-node-reactor"),
			Code("reactor"),
		],
		vec![
			String::from("Full"),
			Code("--Flavor Full"),
			Code("debug-electron"),
			Code("debug-electron-reactor"),
			Code("reactor"),
		],
		vec![
			String::from("Bundled"),
			Code("--Flavor Full+Bundled"),
			Code("debug-bundled"),
			Code("debug-bundled-reactor"),
			Code("reactor"),
		],
		vec![
			String::from("Embedded (`Embedded` preset)"),
			Code("LandPreset=Embedded"),
			Code("debug-embedded"),
			Code("debug-embedded-reactor"),
			Code("reactor"),
		],
		vec![
			String::from("Embedded (`Minimal` preset)"),
			Code("LandPreset=Minimal"),
			Code("debug-minimal"),
			Code("debug-minimal-reactor"),
			Code("reactor"),
		],
	];

	Values.insert(
		String::from("ReactorCompatibilityTable"),
		Block(Table(
			&[
				"Base identity",
				"Base flavor or preset",
				"Base generated profile",
				"Reactor variation",
				"Reactor icon",
			],
			Compatibility_Rows,
		)),
	);

	Values.insert(
		String::from("ReactorBuildCommands"),

		Block(Code_Block(&[
			"# Base build and its separate Reactor variation",

			"cargo land-check-debug-bundled",

			"cargo land-check-debug-bundled-reactor",

			"Maintain Build --Profile debug-bundled-reactor",

			"",

			"# Explicit tier flavor + Reactor feature overlay",

			"Maintain Build --Variant Mountain --Flavor RustOnly+Reactor --Profile debug-mountain",

			"",

			"# Bundled hybrid workbench with the Reactor core enabled",

			"Maintain Build --Variant Bundled/Workbench --Flavor Full+Reactor+Bundled --Profile debug-bundled",

			"",

			"# Render and verify the icon, profiles and manual",

			"Maintain Icon --Flavor Reactor",

			"Maintain Codegen Profiles --Check",

			"Maintain Manual",
		])),
	);

	let mut Related: Vec<String> = vec![
		String::from("- [Build manual index](README.md)"),
		String::from("- [Reactor flavor](Flavors/Reactor.md)"),
		String::from("- [Reactor icon asset](Assets/Icons/reactor/icon.png)"),
		String::new(),
	];

	Related.extend(Related_Docs(""));

	Values.insert(String::from("Related"), Block(Related));

	Render_Template(Catalog, "Reactor", Values)
}


use crate::Model::{Catalog};

use super::Common_Page_Values::Fn as Common_Page_Values;
use super::Block::Fn as Block;
use super::Render_Template::Fn as Render_Template;
use super::Related_Docs::Fn as Related_Docs;
use super::Flavor_Link::Fn as Flavor_Link;
use super::Icon_Label::Fn as Icon_Label;
use super::Icon_Image::Fn as Icon_Image;
use super::Table::Fn as Table;
use super::Code_Block::Fn as Code_Block;
use super::Link::Fn as Link;
use super::Code::Fn as Code;
