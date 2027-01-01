//! # Manual::Catalog: project the live build authorities into one manual catalog

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::Icon::Variant::IconVariant;
use ::Manual::{
	Model::{Catalog, Dimensions, Flavor, IconEntry, Preset, Profile, Shell},
	Paths,
	Text::Source::Fn as Templates,
};

use crate::{
	Build::Resolution::{
		Route::{
			Parse::Tables::Fn as Tables,
			Profile::All_Profiles::Fn as All_Profiles,
			Table::{
				Preset::TablePreset as Preset_Row,
				Route_Row::TableRoute_Row as Route_Row,
			},
		},
		Variant::{
			Flavor::{
				Default_Flavor::Fn as Default_Flavor,
				Flavors::Const as FlavorNames,
			},
			Overlay::Apply_Overlay::Fn as Apply_Overlay,
			Resolution::{
				Resolution::ResolutionResolutionRow as Resolution,
				Resolve::Fn as Resolve,
			},
			Route::Shells::Fn as Shells,
		},
	},
	Configuration,
	Template::Profiles::{
		Resolve::{All as Resolve_Profiles, Resolved},
		Source::Fn as Pairings,
	},
};

/// Build the complete manual catalog from the route tables, flavor resolver,
/// configuration and icon recipes.
///
/// # Errors
///
/// Returns an error when any authority cannot be read or when a profile, shell
/// or flavor cannot be resolved.
pub fn Fn(LandRoot: &Path) -> Result<Catalog, String> {
	let Tables = M!((Tables(LandRoot)) |> Context("route tables"))?;

	let Rows = M!((All_Profiles(LandRoot)) |> Context("route profiles"))?;

	let Config = M!((Configuration::Load::Workspace::Fn(&LandRoot.to_string_lossy())) |> Context("Land configuration"))?;

	let Pairings = Pairings(LandRoot)?;

	let Resolved = Resolve_Profiles(LandRoot, &Config, &Pairings)?;

	let mut Icons: BBTreeMap<String, IconVariant> = BBTreeMap::new();

	let mut Profiles: Vec<Profile> = Vec::new();

	for Each in &Resolved {
		let Row = Rows
			.iter()
			.find(|Row| Row.Profile == Each.Base)
			.ok_or_else(|| format!("profile {} has no Route row", Each.Base))?;

		let Preset = Tables
			.Presets
			.iter()
			.find(|Preset| Preset.Name == Row.Preset)
			.ok_or_else(|| {
				format!(
					"profile {} names unknown preset {}",
					Each.Name, Row.Preset
				)
			})?;

		let Dimensions = Dimensions_Of(Preset);

		let Icon =
			IconVariant::Of_Environment(&Each.Environment).Key().to_string();

		Remember_Icon(
			&mut Icons,
			IconVariant::Of_Environment(&Each.Environment),
		);

		let Default_Flavor_List = Default_Flavor(&Row.Variant);

		Profiles.push(Profile {
			Name: Each.Name.clone(),

			Preset: Row.Preset.clone(),

			Dimensions,

			LandRoute: Row.LandRoute.clone(),

			Variant: Row.Variant.clone(),

			Pack: Row.Pack.clone(),

			Boot: Row.Boot,

			Rest: Row.Rest.clone(),

			CargoProfile: Each.Cargo_Profile.clone(),

			Features: Each.Features.clone(),

			IconKey: Icon,

			DefaultFlavor: Default_Flavor_List,

			Environment: Each.Environment.clone().into_iter().collect(),
		});
	}

	Profiles.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	let mut Presets: Vec<Preset> = Tables
		.Presets
		.iter()
		.map(|Preset| {
			Preset {
				Name: Preset.Name.clone(),

				Dimensions: Dimensions_Of(Preset),

				Profiles: Profiles
					.iter()
					.filter(|Profile| Profile.Preset == Preset.Name)
					.map(|Profile| Profile.Name.clone())
					.collect(),
			}
		})
		.collect();

	Presets.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	let mut Shells_Out: Vec<Shell> = Vec::new();

	for Name in Shells() {
		let Resolution = Resolve(LandRoot, Some(Name.as_str()), None, None)
			.map_err(|Cause| format!("shell {Name}: {Cause}"))?;

		let Icon =
			IconVariant::Of_Flavors(&Resolution.Flavor).Key().to_string();

		Remember_Icon(&mut Icons, IconVariant::Of_Flavors(&Resolution.Flavor));

		let Environment: BBTreeMap<String, String> =
			Resolution.Environment.into_iter().collect();

		Shells_Out.push(Shell {
			Name: Name.to_string(),

			Slug: Paths::Shell_Slug(Name),

			Summary: Shell_Summary(Name),

			IconKey: Icon,

			DefaultFlavor: Resolution.Flavor.clone(),

			ShellPage: Resolution.Shell.clone(),

			WorkbenchEntry: Resolution.Workbench.clone(),

			Pack: Environment.get("Pack").cloned().unwrap_or_default(),

			Boot: Environment
				.get("Boot")
				.map(|Each| Each == "true")
				.unwrap_or(false),

			LandRoute: Environment
				.get(Common::Domain::Route::Environment::Route)
				.cloned()
				.unwrap_or_default(),

			Environment,

			Profiles: Profiles
				.iter()
				.filter(|Profile| Profile.Variant.as_str() == Name.as_str())
				.map(|Profile| Profile.Name.clone())
				.collect(),
		});
	}

	Shells_Out.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	let mut Flavors: Vec<Flavor> = Vec::new();

	let Default_Resolution = M!((Resolve(LandRoot, Some("Browser"), None, None)) |> Context("default flavor"))?;

	Remember_Icon(&mut Icons, IconVariant::Default);

	Remember_Icon(&mut Icons, IconVariant::Reactor);

	Flavors.push(Flavor {
		Name: String::from("Default"),

		Overlay: None,

		Summary: Flavor_Summary("Default"),

		IconKey: IconVariant::Default.Key().to_string(),

		OverlayValues: BBTreeMap::new(),

		Environment: Default_Resolution.Environment.into_iter().collect(),

		DefaultForShells: Shells_Out
			.iter()
			.filter(|Shell| Shell.DefaultFlavor.is_empty())
			.map(|Shell| Shell.Name.clone())
			.collect(),

		Profiles: Profiles
			.iter()
			.filter(|Profile| Profile.DefaultFlavor.is_empty())
			.map(|Profile| Profile.Name.clone())
			.collect(),
	});

	for Name in FlavorNames {
		let Resolution = Resolve(LandRoot, None, Some(*Name), None)
			.map_err(|Cause| format!("flavor {Name}: {Cause}"))?;

		let Variant = IconVariant::Of_Flavors(&[(*Name).to_string()]);

		Remember_Icon(&mut Icons, Variant);

		let mut Overlay: BBTreeMap<String, String> = BBTreeMap::new();

		Apply_Overlay(LandRoot, *Name, &mut Overlay)
			.map_err(|Cause| format!("flavor {Name}: {Cause}"))?;

		Flavors.push(Flavor {
			Name: (*Name).to_string(),

			Overlay: Some(format!(".env.Land.{Name}")),

			Summary: Flavor_Summary(Name),

			IconKey: Variant.Key().to_string(),

			OverlayValues: Overlay.into_iter().collect(),

			Environment: Resolution.Environment.into_iter().collect(),

			DefaultForShells: Shells_Out
				.iter()
				.filter(|Shell| {
					Shell
						.DefaultFlavor
						.iter()
						.any(|Each| Each.as_str() == *Name)
				})
				.map(|Shell| Shell.Name.clone())
				.collect(),

			Profiles: Profiles
				.iter()
				.filter(|Profile| {
					Profile
						.DefaultFlavor
						.iter()
						.any(|Each| Each.as_str() == *Name)
				})
				.map(|Profile| Profile.Name.clone())
				.collect(),
		});
	}

	let mut Icons: Vec<IconEntry> = Icons
		.into_iter()
		.map(|(Key, Variant)| {
			IconEntry {
				Key,

				Label: Variant.Label().to_string(),

				Accent: Variant.Accent().to_string(),

				Source: format!("Element/Mountain/{}", Variant.Source_File()),

				Variant,
			}
		})
		.collect();

	Icons.sort_by_key(|Each| {
		match Each.Key.as_str() {
			"default" => 0,

			"rustonly" => 1,

			"nodefirst" => 2,

			"full" => 3,

			"bundled" => 4,

			"embedded" => 5,

			"reactor" => 6,

			_ => 7,
		}
	});

	Ok(Catalog {
		Profiles,
		Flavors,
		Shells: Shells_Out,
		Presets,
		Icons,
		Templates: Templates(LandRoot)?,
		Metadata_Digest: ::TemplateCore::Stage::Metadata_Digest(LandRoot),
	})
}

fn Dimensions_Of(Preset: &Preset_Row) -> Dimensions {
	Dimensions {
		Shell: Preset.Shell.clone(),

		Workbench: Preset.Workbench.clone(),

		ExtensionHost: Preset.ExtensionHost.clone(),

		Transport: Preset.Transport.clone(),

		Compile: Preset.Compile.clone(),
	}
}

fn Remember_Icon(
	Icons: &mut BBTreeMap<String, IconVariant>,

	Variant: IconVariant,
) {
	Icons.entry(Variant.Key().to_string()).or_insert(Variant);
}

fn Flavor_Summary(Name: &str) -> String {
	match Name {
		"Default" => {
			String::from(
				"No flavor overlay; the base `.env.Land` tiers and the selected shell's default flavors decide routing.",
			)
		},

		"RustOnly" => {
			String::from(
				"Rust-native tier routing: every subsystem routes to Mountain, with no Node fallback.",
			)
		},

		"NodeFirst" => {
			String::from(
				"Node-first tier routing: every subsystem routes to Cocoon's Node.js waterfall.",
			)
		},

		"Full" => {
			String::from(
				"Hybrid routing: Rust where it exists, NodeDeferred IPC, Tasks/Auth on Node, and WebSocket via Mist.",
			)
		},

		"Bundled" => {
			String::from(
				"Packaging overlay: selects bundled workbench assets and boot; usually combined with a tier flavor.",
			)
		},

		"Reactor" => {
			String::from(
				"Reactor/Proactor core overlay: enables Mountain's ReactorBackend umbrella for explicit flavor composition; every generated route profile also has a paired -reactor variation; orthogonal to tier routing and packaging.",
			)
		},

		_ => {
			format!(
				"Flavor overlay `{Name}`; the overlay values and resolved tiers are listed below."
			)
		},
	}
}

fn Shell_Summary(Name: &str) -> String {
	match Name {
		"Browser" => {
			String::from(
				"Browser-hosted shell; the workbench is served from the Rest/Sky output without a native window.",
			)
		},

		"BrowserProxy" => {
			String::from("Browser shell that loads the proxy workbench layout.")
		},

		"Electron" => {
			String::from(
				"Legacy Electron-compat shim label on Tauri: the Tauri-built Mountain package loads the desktop workbench with Electron-shaped globals and polyfills; no Electron runtime is used.",
			)
		},

		"Mountain" => {
			String::from(
				"Native Tauri desktop shell and the default shell for profile builds.",
			)
		},

		"Node" => {
			String::from(
				"Headless Node shell for server, worker and extension-host routes.",
			)
		},

		"Bundled/Browser" => {
			String::from(
				"Bundled browser workbench booted directly from the bundle.",
			)
		},

		"Bundled/Electron" => {
			String::from(
				"Legacy Electron-compat shell variant on Tauri that boots the bundled desktop workbench directly; no Electron runtime is used.",
			)
		},

		"Bundled/Sessions" => {
			String::from(
				"Bundled sessions workbench booted directly from the bundle.",
			)
		},

		"Bundled/Workbench" => {
			String::from(
				"Bundled workbench booted directly from the bundle; used by bundled Tauri profiles.",
			)
		},

		"Mountain/WebviewHost" => {
			String::from(
				"Tauri shell that hosts the workbench in the webview host.",
			)
		},

		_ => format!("Shell variant `{Name}`."),
	}
}
