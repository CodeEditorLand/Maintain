//! # Build::Driver::CLI::Stage::TauriConfigOverride: The tier-dependent Tauri configuration shape, resolved before the CLI

/// The tier-dependent Tauri configuration shape, resolved before the CLI
/// starts: `TierSchemeAssets` selects the host (`Tauri` on disk, `Tauri-Embed`
/// embedded) whose `Host` and `Host_Entry` records give `frontendDist` and
/// the resource map. The `Server` product selects `Tauri-Server`, which
/// places the node server tree and embeds no frontend (its `FrontendDist` is
/// the server URL).
/// When the caller supplies a generated icon set, the same override carries
/// its ordered `bundle.icon` list and `app.trayIcon.iconPath`; Tauri's JSON
/// Patch merge preserves the base tray fields.
/// When `.vscode/land-config.json` enables `binary.updater` with a non-empty
/// `pubkey` and endpoints, the override also emits `bundle.createUpdaterArtifacts:
/// true` and `plugins.updater` (endpoints, pubkey, passive Windows install
/// mode) from that single owner; otherwise the tracked
/// `createUpdaterArtifacts: false` is preserved so unsigned bundle builds do
/// not demand `TAURI_SIGNING_PRIVATE_KEY`.
///
/// The override also carries the product version
/// (`Common::Generated::BuildInfo::Version`, projected from
/// `Element/Sky/Public/product.json`) and blanks `build.beforeBuildCommand`:
/// Maintain builds the Sky pages and materializes the embedded frontend before
/// the Tauri CLI starts, so Tauri's tracked hook would run the same `--force`
/// turbo build a second time. `tauri-cli` skips an empty hook
/// (`helpers::run_hook`), so the blank string is a no-op rather than a failure.
///
/// The override is the single effective host shape for both `Maintain Build`
/// and `Maintain Run` (`Run::Setup::CLI::Launch::Execute::Fn` and
/// `Run::Lifecycle::Process::Orchestrate` call this with the same route
/// environment). `tauri.conf.prod.json` is not selected: the tracked
/// `tauri.conf.json` remains the authored base config (its `version` is spliced
/// by `Maintain.Codegen.Identity` from the product version, never by a build
/// script) and this override supplies the release/dev `frontendDist`, resource
/// map and version.
///
/// # Errors
///
/// Returns a refusal message when the working directory, the product
/// environment, or the `Host`/`Host_Entry` store reads fail, or when the
/// selected host row is absent. The caller refuses the build or run instead
/// of silently dropping `--config`.
pub(crate) fn Fn(
	Environment:&BBTreeMap<String, String>,

	Icons:Option<&::Icon::Set::Struct>,
) -> Result<String, String> {
	let CWD = std::env::current_dir().map_err(|Cause| {
		format!("TauriConfigOverride: no working directory: {Cause}")
	})?;

	// The generated route profile descriptor owns the compiler profile. The
	// resolved environment publishes that generated name as `LandBundleProfile`
	// (from `Build::Contract::Decision::Environment_Pairs`); `Profile` is
	// accepted for a caller that names the profile directly. Only a custom
	// profile without a descriptor falls back to the name/`NODE_ENV` heuristic.
	// One shared predicate keeps this override, the export tier and the Rest
	// build stage on the same answer.
	//
	// The four host keys come from the one `Host::Tauri_Environment` merge: a
	// caller value wins, the product environment fills the rest, and
	// `TierSchemeAssets` defaults to `Embedded`. The package source and the
	// verification manifest call the same owner, so the resource map Tauri
	// bundles and the package copies cannot disagree.
	let Merged = crate::Build::Resolution::Host::Tauri_Environment::Fn(
		&CWD,
		Environment,
	)
	.map_err(|Cause| format!("TauriConfigOverride: {Cause}"))?;

	let BinaryName = Compositional::Environment::Manifest::Binary_Name::Fn(
		&CWD.join("Element/Mountain/Cargo.toml"),
	)
	.unwrap_or_else(|| String::from("Mountain"));

	let WorkbenchRoute =
		crate::Build::Resolution::Host::Workbench_Route::Fn(&BinaryName);

	let Resolution = M!((crate::Build::Resolution::Host::Resolve::Fn(&Merged, &WorkbenchRoute)) |> Context("TauriConfigOverride"))?;

	let mut Resources = serde_json::Map::new();

	for (Key, To) in Resolution.Resources {
		Resources.insert(Key, serde_json::Value::String(To));
	}

	let mut Config = serde_json::json!({
		"build": { "frontendDist": Resolution.FrontendDist },
		"bundle": { "resources": serde_json::Value::Object(Resources) },
		"version": Common::Generated::BuildInfo::Version,
	});

	Apply_Profile_Capability(&CWD, Environment, &mut Config)?;

	Blank_Before_Build(&mut Config);

	Apply_Icons(&mut Config, Icons);

	Apply_Updater(&mut Config, &CWD);

	Ok(Config.to_string())
}

/// Opt-in per-profile Tauri capability selection.
///
/// When `LAND_TAURI_PROFILE_ACL=1` is set for the build, inline the active
/// profile's capability (derived fresh from the canonical profile/feature,
/// handler, descriptor and CSP sources through
/// `Tools::TauriSurface::ProfileProjectionFor`) into
/// `app.security.capabilities`. Tauri then resolves only that capability for
/// the build instead of every file in `capabilities/`, so the embedded ACL
/// grants only the commands active under this profile's features.
///
/// Off by default: without the opt-in flag the override does not touch
/// `app.security.capabilities` and builds keep the aggregate
/// `capabilities/default.json` grant. When the flag is set, a missing profile
/// name or a projection failure refuses the build rather than silently
/// falling back to the aggregate grant.
fn Apply_Profile_Capability(
	CWD:&std::path::Path,

	Environment:&BBTreeMap<String, String>,

	Config:&mut serde_json::Value,
) -> Result<(), String> {
	let Flag = |Value:&str| matches!(Value, "1" | "true" | "TRUE" | "True");

	if !(Environment
		.get(crate::Tools::TauriSurface::PROFILE_ACL_ENV)
		.map(|Value| Flag(Value.as_str()))
		.unwrap_or(false)
		|| Hosted::Environment::Read::String(
			crate::Tools::TauriSurface::PROFILE_ACL_ENV,
		)
		.map(|Value| Flag(Value.as_str()))
		.unwrap_or(false))
	{
		return Ok(());
	}

	let Profile = Environment
		.get("LandBundleProfile")
		.cloned()
		.or_else(|| Hosted::Environment::Read::String("LandBundleProfile"))
		.ok_or_else(|| {
			format!(
				"TauriConfigOverride: {} requires LandBundleProfile in the build environment",

				crate::Tools::TauriSurface::PROFILE_ACL_ENV
			)
		})?;

	let Projection =
		crate::Tools::TauriSurface::ProfileProjectionFor(CWD, &Profile)
			.map_err(|Cause| format!("TauriConfigOverride: {Cause}"))?;

	let mut Capability:serde_json::Value =
		serde_json::from_str(&Projection.CapabilityJSON).map_err(|Cause| {
			format!("TauriConfigOverride: profile capability: {Cause}")
		})?;

	if let Some(Object) = Capability.as_object_mut() {
		Object.remove("$schema");
	}

	Config["app"]["security"]["capabilities"] = serde_json::json!([Capability]);

	Ok(())
}

/// Blank Tauri's `beforeBuildCommand` hook.
///
/// Maintain's build driver already ran `pnpm run prepublishOnly
/// --filter=@codeeditorland/sky --force` and materialized `Target/frontend`
/// before starting `pnpm tauri build`. Leaving the tracked hook in place made
/// Tauri run the same four uncached turbo tasks a second time (measured
/// 12.3 s per Tauri profile in the 96-profile matrix) and rewrite
/// `Sky/Target` after the frontend had been materialized. `tauri-cli`'s
/// `helpers::run_hook` treats `HookCommand::Script("")` as no hook, so an
/// empty string disables it without a config schema change. `tauri dev`
/// never runs `beforeBuildCommand`, so the shared Run override is unaffected.
fn Blank_Before_Build(Config:&mut serde_json::Value) {
	Config["build"]["beforeBuildCommand"] = serde_json::json!("");
}

fn Apply_Icons(
	Config:&mut serde_json::Value,

	Icons:Option<&::Icon::Set::Struct>,
) {
	if let Some(Icons) = Icons {
		Config["bundle"]["icon"] = serde_json::json!(Icons.Bundle);

		Config["app"]["trayIcon"] = serde_json::json!({
			"iconPath": Icons.Tray,
		});
	}
}

/// Project the single `binary.updater` owner onto Tauri's updater surface.
///
/// `bundle.createUpdaterArtifacts` and `plugins.updater` are emitted only when
/// `.vscode/land-config.json` declares `binary.updater.enabled: true`, a
/// non-empty `pubkey` and at least one endpoint. An unconfigured or unsigned
/// build keeps the tracked `createUpdaterArtifacts: false`, so an ordinary
/// bundle build never demands `TAURI_SIGNING_PRIVATE_KEY`. The endpoints,
/// public key and Windows install mode come from that one owner, never from a
/// second table in `tauri.conf.json`.
fn Apply_Updater(Config:&mut serde_json::Value, CWD:&std::path::Path) {
	let Loaded = crate::Configuration::Load::Fn(
		&CWD.join(".vscode").join("land-config.json"),
	)
	.ok();

	Apply_Updater_Settings(
		Config,
		Loaded
			.as_ref()
			.and_then(|Each| Each.Binary.as_ref())
			.and_then(|Each| Each.Updater.as_ref()),
	);
}

fn Apply_Updater_Settings(
	Config:&mut serde_json::Value,

	Updater:Option<&::ConfigurationCore::Binary::Updater::Struct>,
) {
	let Some(Updater) = Updater else {
		return;
	};

	if Updater.Enabled != Some(true) {
		return;
	}

	let Some(Pubkey) = Updater
		.Pubkey
		.as_deref()
		.map(str::trim)
		.filter(|Each| !Each.is_empty())
	else {
		return;
	};

	let Endpoints = Updater.Endpoints.clone().unwrap_or_default();

	if Endpoints.is_empty() {
		return;
	}

	Config["bundle"]["createUpdaterArtifacts"] = serde_json::json!(true);

	Config["plugins"]["updater"] = serde_json::json!({
		"dangerousInsecureTransportProtocol": false,
		"endpoints": Endpoints,
		"pubkey": Pubkey,
		"windows": { "installMode": "passive" },
	});
}

#[cfg(test)]
mod tests {
	use std::path::PathBuf;

	use bbtree::unsync::BBTreeMap;
	use ::Icon::{Set::Struct as IconSet, Variant::Enum as IconVariant};

	use super::{Apply_Icons, Apply_Updater_Settings, Blank_Before_Build};

	#[test]
	fn before_build_hook_is_blanked_so_tauri_does_not_rebuild_sky() {
		let mut Config = serde_json::json!({
			"build": { "frontendDist": "Target/frontend" },
			"bundle": { "resources": {} },
		});

		Blank_Before_Build(&mut Config);

		assert_eq!(Config["build"]["beforeBuildCommand"], "");

		assert_eq!(Config["build"]["frontendDist"], "Target/frontend");
	}

	#[test]
	fn icon_override_carries_bundle_and_tray_paths() {
		let mut Config = serde_json::json!({
			"build": {},
			"bundle": { "resources": {} },
		});

		Apply_Icons(
			&mut Config,
			Some(&IconSet {
				Variant:IconVariant::RustOnly,

				Directory:PathBuf::new(),

				Files:Vec::new(),

				Bundle:vec![String::from("Target/Icon/rustonly/32x32.png")],

				Tray:String::from("Target/Icon/rustonly/icon.png"),
			}),
		);

		assert_eq!(
			Config["bundle"]["icon"][0],
			"Target/Icon/rustonly/32x32.png"
		);

		assert_eq!(
			Config["app"]["trayIcon"]["iconPath"],
			"Target/Icon/rustonly/icon.png"
		);

		assert!(Config["bundle"]["resources"].is_object());
	}

	#[test]
	fn updater_override_requires_enabled_pubkey_and_endpoint() {
		let Updater = |Enabled:bool, Pubkey:&str, Endpoints:Vec<String>| {
			::ConfigurationCore::Binary::Updater::Struct {
				Enabled:Some(Enabled),

				Endpoints:Some(Endpoints),

				Pubkey:Some(Pubkey.to_string()),
			}
		};

		let mut Config = serde_json::json!({
			"bundle": { "resources": {} },
		});

		Apply_Updater_Settings(
			&mut Config,
			Some(&Updater(true, "", vec![String::from("https://releases.editor.land")])),
		);

		assert!(Config["bundle"]["createUpdaterArtifacts"].is_null());

		assert!(Config["plugins"]["updater"].is_null());

		Apply_Updater_Settings(
			&mut Config,
			Some(&Updater(
				true,
				"RWQAAQIDBAUGBw==",
				vec![String::from("https://releases.editor.land")],
			)),
		);

		assert_eq!(Config["bundle"]["createUpdaterArtifacts"], true);

		assert_eq!(
			Config["plugins"]["updater"]["pubkey"],
			"RWQAAQIDBAUGBw=="
		);

		assert_eq!(
			Config["plugins"]["updater"]["endpoints"][0],
			"https://releases.editor.land"
		);
	}
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use colored::Colorize;
use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::Command::Stream;

use crate::{
	Build::Driver::CLI::{
		Compile::{
			Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources,
			Compile_Cocoon::Fn as Compile_Cocoon,
			Compile_Wind::Fn as Compile_Wind,
			Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest,
			Wind_IPC_Digest::Fn as Wind_IPC_Digest,
		},
		Environment::{
			Featureless_Defaults::Fn as Featureless_Defaults,
			Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend,
			Publish_Environment::Fn as Publish_Environment,
			Relevant::Fn as Relevant,
			Web::Fn as Web,
		},
		Producer::Rest_Producer::Struct as Rest_Producer,
		Resolve::{
			Build::Fn as Build,
			Dispatch::Fn as Dispatch,
			Route_Profiles::Fn as Route_Profiles,
			Route_Show::Fn as Route_Show,
			VariantBuild::Fn as VariantBuild,
		},
		Size::{Dir_Bytes::Fn as Dir_Bytes, Size::Fn as Size},
		Stage::{
			Execute::Fn as Execute,
			Prepare::Fn as Prepare,
			Server::Fn as Server,
			Stage_Sidecar::Fn as Stage_Sidecar,
		},
	},
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
};
use self::Fn as TauriConfigOverride;
