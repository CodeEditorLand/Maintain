//! # Build::Host: the host adapter, frontend and resource map one Tauri build reads
//!
//! ## Contract
//!
//! - `Resolve(Environment, WorkbenchRoute) -> Type<Resolution>`: selects the
//!   host adapter (`Tauri-Server` when `Product=Server`, else `Tauri` when
//!   `TierSchemeAssets=FileSystem` and `Tauri-Embed` otherwise), reads the host
//!   row and its `Disk` `Host_Entry` rows from the compiled-in `Store::Host` /
//!   `Store::Host::Entry` defaults, filters a named variant's
//!   `Favicon`/`Isolation`/`Manifest.json` entries, rewrites `MountainRoute/`
//!   to `{WorkbenchRoute}/`, and returns the host id, the `frontendDist` value
//!   and the resource map (key relative to `Element/Mountain`, destination).
//!   Both Tauri hosts (`Tauri`, `Tauri-Embed`) resolve `frontendDist` to the
//!   embedded `../Sky/Target` directory because the localhost plugin serves
//!   only Tauri's embedded asset map; only `Tauri-Server` resolves to a URL.
//! - `MUST` be the one resolver: `Build::CLI::TauriConfigOverride` (the
//!   `--config` override) and `Build::Mountain::Tauri::Configure_Tauri` (the
//!   `tauri.conf.json` rewrite) both consume it, so the two cannot disagree.
//! - `Server_Entry() -> String`: the `To` of the `Tauri-Server` row that places
//!   `serve.js` - the bundled server entry path the runtime launcher probes.
//!
//! ## Limits
//!
//! - Reads the compiled-in defaults only; it does not open a store file.
//! - Does not write `tauri.conf.json` or copy resources.

use bbtree::unsync::BBTreeMap;

use crate::Runtime::Error::{Enum, Result::Type};

/// One resolved host: which adapter, what `frontendDist`, which resources.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolution {

	/// The host adapter id (`Tauri`, `Tauri-Embed`, `Tauri-Server`).
	pub Host:String,

	/// The `build.frontendDist` value (a directory for the embedded asset map
	/// - `Tauri` and `Tauri-Embed` - a URL for the server tier so nothing is
	/// embedded).
	pub FrontendDist:String,

	/// `(key relative to Element/Mountain, destination)` pairs, in row order.
	pub Resources:Vec<(String, String)>,
}

/// The Tauri resource key of a repo-relative source address (relative to
/// `Element/Mountain`, where `tauri.conf.json` lives).
pub fn Resource_Key(From:&str) -> String {

	match From.strip_prefix("Element/Mountain/") {
		Some(Rest) => Rest.to_string(),

		None => {
			match From.strip_prefix("Element/") {
				Some(Rest) => format!("../{Rest}"),

				None => From.to_string(),
			}
		},
	}
}

/// The workbench-route resource folder for a manifest's binary name.
pub fn Workbench_Route(BinaryName:&str) -> String {

	match BinaryName {
		"Mountain" => String::from("MountainRoute"),

		Other => Other.to_string(),
	}
}

/// Resolve the host adapter, `frontendDist` and resource map for `Environment`.
///
/// # Errors
///
/// Returns `Enum::Refused` when the selected host row is absent from the
/// compiled-in `Store::Host` defaults.
pub fn Resolve(
	Environment:&BBTreeMap<String, String>,

	WorkbenchRoute:&str,
) -> Type<Resolution> {

	// The `Embedded` and `Minimal` presets load the workbench from the Tauri
	// asset protocol (`WebviewUrl::App("index.html")`), which needs the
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

	let HostRow = Store::Host::Defaults()
		.into_iter()
		.find(|Each| Each.ID == Host)
		.ok_or_else(|| {
			Enum::Refused(format!("no Host row `{Host}` in Store::Host"))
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
			let LandRoot = crate::Runtime::Root::Fn()?;

			crate::Build::Route::Preset_Row(&LandRoot, &Preset_Name)?
		},
	};

	let mut Resources:Vec<(String, String)> = Vec::new();

	for Entry in Store::Host::Entry::Defaults() {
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

/// The bundled `serve.js` resource path the server launcher probes
/// (`Server/Target/Microsoft/VSCode/serve.js`), taken from the `Tauri-Server`
/// host entries.
pub fn Server_Entry() -> String {

	Store::Host::Entry::Defaults()
		.into_iter()
		.find(|Each| {
			Each.Host == "Tauri-Server" && Each.To.ends_with("/serve.js")
		})
		.map(|Each| Each.To)
		.unwrap_or_default()
}

/// Whether a host entry's artefact is needed by the preset's dimensions.
fn Needed(
	Entry:&Store::Host::Entry::Type,

	Preset:&crate::Build::Route::Preset,
) -> bool {

	let To = Entry.To.as_str();

	if To.starts_with("Cocoon/") || Entry.From.as_str().contains("/Cocoon/") {
		return Preset.ExtensionHost == "CocoonNode"
			|| Preset.ExtensionHost == "CocoonInProcess";
	}

	if To.ends_with("Vine.proto") {
		return Preset.ExtensionHost == "CocoonNode";
	}

	if To.ends_with("node_modules.asar") {
		return Preset.Shell == "Electron";
	}

	if To == "Worker.js" || To == "Worker" || To == "Telemetry" {
		return Preset.Shell == "Tauri"
			&& Preset.Workbench != "Server"
			&& Preset.Workbench != "None";
	}

	if To.starts_with("Static/Application/")

		|| To == "Static/extensions"
		|| To.starts_with("Static/extensions/")

	{
		return Preset.Workbench != "Server" && Preset.Workbench != "None";
	}

	true
}
