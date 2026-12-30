//! # Build::Resolution::Host::Resolve: Resolve the host adapter, `frontendDist` and resource map for `Environment`.
//!
//! The host adapter and embedded-scheme flag come from the typed
//! `KnowledgeDCE::Decide::ResolveHostOf` machine (`Host_And_Embedded`): the
//! build and the DCE plan read one derivation instead of two copies of the
//! `Product` / `LandPreset` / `TierSchemeAssets` rule.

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
	let (Host, EmbeddedAssets) = Host_And_Embedded(Environment);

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
	// and `node_modules.asar` only for the legacy Electron-compat shell label
	// (still a Tauri-built package; no Electron runtime). Without a preset
	// (`LandPreset` unset, e.g. a plain cargo build) every disk entry is kept.
	let Preset_Name =
		Environment.get("LandPreset").cloned().unwrap_or_default();

	let Preset = match Preset_Name.is_empty() {
		true => None,

		false => {
			let LandRoot = ::Runtime::Root::Fn::Fn()?;

			crate::Build::Resolution::Route::Preset::Preset_Row::Fn(
				&LandRoot,
				&Preset_Name,
			)?
		},
	};

	let mut Resources:Vec<(String, String)> = Vec::new();

	for Row in Rest::Bundle::ResourceTable::Collect::From_Host(&Host).Rows {
		if Row.Mode != Rest::Bundle::ResourceTable::Model::Mode::Disk {
			continue;
		}

		let Destination = Row.Destination;

		// A named variant places only its own Sky/Target entry.
		if !Variant.is_empty()
			&& matches!(
				Destination.as_str(),
				"Favicon" | "Isolation" | "Manifest.json"
			)
			&& Destination != Variant
		{
			continue;
		}

		if let Some(Preset) = &Preset {
			if !Needed(&Row.Source, &Destination, Preset) {
				continue;
			}
		}

		// The workbench route follows the manifest's binary name.
		let To = match Destination.strip_prefix("MountainRoute/") {
			Some(Rest) => format!("{WorkbenchRoute}/{Rest}"),

			None => Destination.clone(),
		};

		Resources.push((Resource_Key(&Row.Source), To));
	}

	Ok(Resolution {
		Host,
		FrontendDist:match HostRow.FrontendDist.is_empty() {
			true => String::from("../Sky/Target"),

			false => HostRow.FrontendDist,
		},
		Resources,
		EmbeddedAssets,
	})
}

/// The host adapter and embedded-scheme flag for one environment, derived by
/// the typed `KnowledgeDCE::Decide::ResolveHostOf` machine.
///
/// Only the keys the adapter reads travel into the machine: `Product`,
/// `LandPreset` and `TierSchemeAssets`. A plain cargo build without them gets
/// the machine's defaults (no product override, no preset override,
/// `SchemeAssets=Embedded` -> `Tauri-Embed`).
pub fn Host_And_Embedded(
	Environment:&BBTreeMap<String, String>,
) -> (String, bool) {
	let mut Env:BTreeMap<String, String> = BTreeMap::new();

	if let Some(Value) = Environment.get("LandPreset") {
		let _ = Env.insert(String::from("LandPreset"), Value.clone());
	}

	if let Some(Value) = Environment.get("Product") {
		let _ = Env.insert(String::from("Product"), Value.clone());
	}

	let Descriptor = crate::KnowledgeDCE::Values::Descriptor {
		Name:String::new(),

		Base:String::new(),

		Reactor:false,

		Cargo_Profile:String::new(),

		Preset:Env.get("LandPreset").cloned().unwrap_or_default(),

		Shell:String::new(),

		Workbench:String::new(),

		ExtensionHost:String::new(),

		Transport:String::new(),

		Preset_Compile:String::new(),

		LandRoute:String::new(),

		Variant:String::new(),

		Pack:String::new(),

		Boot:false,

		Product:Env.get("Product").cloned().unwrap_or_default(),

		Flavor:String::new(),

		Icon:String::new(),

		Route_Features:Vec::new(),

		DevLog:false,

		Features:Vec::new(),
	};

	let mut Tiers:BTreeMap<String, String> = BTreeMap::new();

	let _ = Tiers.insert(
		String::from("SchemeAssets"),
		Environment
			.get("TierSchemeAssets")
			.cloned()
			.unwrap_or_else(|| String::from("Embedded")),
	);

	crate::KnowledgeDCE::Decide::ResolveHostOf(&Descriptor, &Env, &Tiers)
}

/// The host adapter and embedded-scheme flag for the current process
/// environment (the Mountain build script and the CLI child both inherit the
/// resolved `Product` / `LandPreset` / `TierSchemeAssets`).
pub fn Host_And_Embedded_Of_Process() -> (String, bool) {
	let mut Environment:BBTreeMap<String, String> = Default::default();

	for Key in ["LandPreset", "Product", "TierSchemeAssets"] {
		if let Some(Value) = Hosted::Environment::Read::String(Key) {
			let _ = Environment.insert(String::from(Key), Value);
		}
	}

	Host_And_Embedded(&Environment)
}

use std::collections::BTreeMap;

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Resolution::Host::{
		Needed::Fn as Needed,
		Resolution::Struct as Resolution,
		Resource_Key::Fn as Resource_Key,
		Server_Entry::Fn as Server_Entry,
		Workbench_Route::Fn as Workbench_Route,
	},
};
use self::Fn as Resolve;
