//! # Build::Resolution::Host::Resolve: Resolve the host adapter, `frontendDist` and resource map for `Environment`.

/// Resolve the host adapter, `frontendDist` and resource map for `Environment`.
///
/// # Errors
///
/// Returns `Enum::Refused` when the selected host row is absent from the
/// compiled-in `Store::Interface::Host` defaults.
pub fn Fn(
	Environment:&BBTreeMap<String, String>,

	WorkbenchRoute:&str,
) -> Type<Resolution> {

	// The `Embedded` and `Minimal` presets load the workbench from the Tauri
	// asset protocol (`WebviewURL::App("index.html")`), which needs the
	// frontend embedded in the binary whatever the tier scheme says.
	let Embedded_Preset = matches!(
		Environment.get("LandPreset").map(String::as_str),

		Some("Embedded") | Some("Minimal")
	);

	let Host = match Environment.get("Product").cloned().unwrap_or_default()

		== "Server"
	{
		true => "Tauri-Server",

		false => {
			match Environment
				.get("TierSchemeAssets")
				.cloned()
				.unwrap_or_else(|| String::from("Embedded"))

				== "FileSystem"
				&& !Embedded_Preset
			{
				true => "Tauri",

				false => "Tauri-Embed",
			}
		},
	};

	let HostRow = Store::Interface::Host::Defaults()
		.into_iter()
		.find(|Each| Each.ID == Host)
		.ok_or_else(|| {
			Enum::Refused(format!(
				"no Host row `{Host}` in Store::Interface::Host"
			))
		})?;

	let Variant = Environment.get("Variant").cloned().unwrap_or_default();

	// The preset's dimensions decide which host entries the variant needs:
	// `Cocoon`/`Vine.proto` only for a Cocoon extension host, `Worker.js` only
	// for a Tauri page, `Static/Application/*` only for a non-Server workbench,
	// and `node_modules.asar` only for the Electron shell. Without a preset
	// (`LandPreset` unset, e.g. a plain cargo build) every disk entry is kept.
	let Preset_Name =
		Environment.get("LandPreset").cloned().unwrap_or_default();

	let Preset = match Preset_Name.is_empty() {
		true => None,

		false => {
			let LandRoot = crate::Runtime::Root::Fn::Fn()?;

			crate::Build::Resolution::Route::Preset::Preset_Row::Fn(
				&LandRoot,

				&Preset_Name,
			)?
		},
	};

	let mut Resources:Vec<(String, String)> = Vec::new();

	for Entry in Store::Interface::Host::Declaration::Entry::Defaults() {
		if Entry.Host != Host || Entry.Mode != "Disk" {
			continue;
		}

		// A named variant places only its own Sky/Target entry.
		if !Variant.is_empty()

			&& matches!(
				Entry.To.as_str(),

				"Favicon" | "Isolation" | "Manifest.json"
			)

			&& Entry.To != Variant
		{
			continue;
		}

		if let Some(Preset) = &Preset {
			if !Needed(&Entry, Preset) {
				continue;
			}
		}

		// The workbench route follows the manifest's binary name.
		let To = match Entry.To.strip_prefix("MountainRoute/") {
			Some(Rest) => format!("{WorkbenchRoute}/{Rest}"),

			None => Entry.To.clone(),
		};

		Resources.push((Resource_Key(&Entry.From), To));
	}

	let FrontendDist = match HostRow.FrontendDist.is_empty() {
		true => String::from("../Sky/Target"),

		false => HostRow.FrontendDist,
	};

	Ok(Resolution { Host:String::from(Host), FrontendDist, Resources })
}

use bbtree::unsync::BBTreeMap;

use crate::{
	Build::Resolution::Host::{
		Needed::Fn as Needed,
		Resolution::Struct as Resolution,
		Resource_Key::Fn as Resource_Key,
		Server_Entry::Fn as Server_Entry,
		Workbench_Route::Fn as Workbench_Route,
	},
	Runtime::Error::{Enum, Result::Type},
};

use self::Fn as Resolve;
