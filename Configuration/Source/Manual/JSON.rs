//! # Manual::JSON: the machine-readable build-manual index

use serde_json::{Value, json};

use crate::Manual::{
	Model::{Catalog, Dimensions},
	Paths,
};

/// Render the machine-readable index for every build dimension.
///
/// # Errors
///
/// Returns an error when the catalog cannot be serialised to JSON.
pub fn Fn(Catalog:&Catalog) -> Result<String, String> {
	let Icons:Vec<Value> = Catalog
		.Icons
		.iter()
		.map(|Icon| {
			json!({
				"key": Icon.Key,
				"label": Icon.Label,
				"accent": Icon.Accent,
				"directory": Paths::Icon_Dir(&Icon.Key),
				"image": Paths::Icon_Image(&Icon.Key),
			})
		})
		.collect();

	let Presets:Vec<Value> = Catalog
		.Presets
		.iter()
		.map(|Preset| {
			json!({
				"name": Preset.Name,
				"dimensions": Dimensions_Value(&Preset.Dimensions),
				"profiles": Preset.Profiles,
			})
		})
		.collect();

	let Profiles:Vec<Value> = Catalog
		.Profiles
		.iter()
		.map(|Profile| {
			json!({
				"name": Profile.Name,
				"page": Paths::Profile_Path(&Profile.Name),
				"preset": Profile.Preset,
				"dimensions": Dimensions_Value(&Profile.Dimensions),
				"landRoute": Profile.LandRoute,
				"variant": Profile.Variant,
				"pack": Profile.Pack,
				"boot": Profile.Boot,
				"product": Profile.Rest,
				"cargoProfile": Profile.CargoProfile,
				"cargoFeatures": Profile.Features,
				"icon": Profile.IconKey,
				"defaultFlavor": Profile.DefaultFlavor,
				"environment": Profile.Environment,
			})
		})
		.collect();

	let Flavors:Vec<Value> = Catalog
		.Flavors
		.iter()
		.map(|Flavor| {
			json!({
				"name": Flavor.Name,
				"page": Paths::Flavor_Path(&Flavor.Name),
				"overlay": Flavor.Overlay,
				"summary": Flavor.Summary,
				"icon": Flavor.IconKey,
				"overlayValues": Flavor.OverlayValues,
				"environment": Flavor.Environment,
				"defaultForShells": Flavor.DefaultForShells,
				"profiles": Flavor.Profiles,
			})
		})
		.collect();

	let Shells:Vec<Value> = Catalog
		.Shells
		.iter()
		.map(|Shell| {
			json!({
				"name": Shell.Name,
				"slug": Shell.Slug,
				"page": Paths::Shell_Path(&Shell.Name),
				"summary": Shell.Summary,
				"icon": Shell.IconKey,
				"defaultFlavor": Shell.DefaultFlavor,
				"shellPage": Shell.ShellPage,
				"workbenchEntry": Shell.WorkbenchEntry,
				"pack": Shell.Pack,
				"boot": Shell.Boot,
				"landRoute": Shell.LandRoute,
				"environment": Shell.Environment,
				"profiles": Shell.Profiles,
			})
		})
		.collect();

	let Value = json!({
		"schema": "land.build-manual/v1",
		"generatedBy": "Maintain Manual",
		"sources": [
			"Element/Mountain/Configuration/Source/Route/Table",
			".vscode/land-config.json",
			".config/land/profiles.toml",
			".env.Land*",
			"Element/Mountain/app-icon.svg",
		],
		"manual": Paths::Root,
		"index": Paths::Readme,
		"counts": {
			"profiles": Catalog.Profiles.len(),
			"presets": Catalog.Presets.len(),
			"shells": Catalog.Shells.len(),
			"flavors": Catalog.Flavors.len(),
			"icons": Catalog.Icons.len(),
		},
		"icons": Icons,
		"presets": Presets,
		"profiles": Profiles,
		"flavors": Flavors,
		"shells": Shells,
	});

	let mut Text = serde_json::to_string_pretty(&Value)
		.map_err(|Cause| format!("manual index JSON: {Cause}"))?;

	Text.push('\n');

	Ok(Text)
}

fn Dimensions_Value(Dimensions:&Dimensions) -> Value {
	json!({
		"shell": Dimensions.Shell,
		"workbench": Dimensions.Workbench,
		"extensionHost": Dimensions.ExtensionHost,
		"transport": Dimensions.Transport,
		"compile": Dimensions.Compile,
	})
}
