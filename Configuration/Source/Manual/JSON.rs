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
				"accent": Icon.Accent,
				"directory": Paths::Icon_Dir(&Icon.Key),
				"image": Paths::Icon_Image(&Icon.Key),
				"key": Icon.Key,
				"label": Icon.Label,
				"source": Icon.Source,
			})
		})
		.collect();

	let Presets:Vec<Value> = Catalog
		.Presets
		.iter()
		.map(|Preset| {
			json!({
				"dimensions": Dimensions_Value(&Preset.Dimensions),
				"name": Preset.Name,
				"profiles": Preset.Profiles,
			})
		})
		.collect();

	let Profiles:Vec<Value> = Catalog
		.Profiles
		.iter()
		.map(|Profile| {
			json!({
				"boot": Profile.Boot,
				"cargoFeatures": Profile.Features,
				"cargoProfile": Profile.CargoProfile,
				"defaultFlavor": Profile.DefaultFlavor,
				"dimensions": Dimensions_Value(&Profile.Dimensions),
				"environment": Profile.Environment,
				"icon": Profile.IconKey,
				"landRoute": Profile.LandRoute,
				"name": Profile.Name,
				"pack": Profile.Pack,
				"page": Paths::Profile_Path(&Profile.Name),
				"preset": Profile.Preset,
				"product": Profile.Rest,
				"variant": Profile.Variant,
			})
		})
		.collect();

	let Flavors:Vec<Value> = Catalog
		.Flavors
		.iter()
		.map(|Flavor| {
			json!({
				"defaultForShells": Flavor.DefaultForShells,
				"environment": Flavor.Environment,
				"icon": Flavor.IconKey,
				"name": Flavor.Name,
				"overlay": Flavor.Overlay,
				"overlayValues": Flavor.OverlayValues,
				"page": Paths::Flavor_Path(&Flavor.Name),
				"profiles": Flavor.Profiles,
				"summary": Flavor.Summary,
			})
		})
		.collect();

	let Shells:Vec<Value> = Catalog
		.Shells
		.iter()
		.map(|Shell| {
			json!({
				"boot": Shell.Boot,
				"defaultFlavor": Shell.DefaultFlavor,
				"environment": Shell.Environment,
				"icon": Shell.IconKey,
				"landRoute": Shell.LandRoute,
				"name": Shell.Name,
				"pack": Shell.Pack,
				"page": Paths::Shell_Path(&Shell.Name),
				"profiles": Shell.Profiles,
				"shellPage": Shell.ShellPage,
				"slug": Shell.Slug,
				"summary": Shell.Summary,
				"workbenchEntry": Shell.WorkbenchEntry,
			})
		})
		.collect();

	let Value = json!({
		"counts": {
			"flavors": Catalog.Flavors.len(),
			"icons": Catalog.Icons.len(),
			"presets": Catalog.Presets.len(),
			"profiles": Catalog.Profiles.len(),
			"shells": Catalog.Shells.len(),
		},
		"flavors": Flavors,
		"generatedBy": "Maintain Manual",
		"icons": Icons,
		"index": Paths::Readme,
		"manual": Paths::Root,
		"presets": Presets,
		"profiles": Profiles,
		"schema": "land.build-manual/v1",
		"shells": Shells,
		"sources": [
			"Element/Mountain/Configuration/Source/Route/Table",
			".vscode/land-config.json",
			".config/land/profiles.toml",
			".env.Land*",
			"Element/Mountain/app-icon.svg",
			"Element/Mountain/app-icon-reactor.svg",
		],
	});

	let mut Text = serde_json::to_string_pretty(&Value)
		.map_err(|Cause| format!("manual index JSON: {Cause}"))?;

	Text.push('\n');

	Ok(Text)
}

fn Dimensions_Value(Dimensions:&Dimensions) -> Value {
	json!({
		"compile": Dimensions.Compile,
		"extensionHost": Dimensions.ExtensionHost,
		"shell": Dimensions.Shell,
		"transport": Dimensions.Transport,
		"workbench": Dimensions.Workbench,
	})
}
