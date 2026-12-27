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
/// The override also blanks `build.beforeBuildCommand`: Maintain builds the
/// Sky pages and materializes the embedded frontend before the Tauri CLI
/// starts, so Tauri's tracked hook would run the same `--force` turbo build a
/// second time. `tauri-cli` skips an empty hook (`helpers::run_hook`), so the
/// blank string is a no-op rather than a failure.
///
/// The override is the single effective host shape for both `Maintain Build`
/// and `Maintain Run` (`Run::Setup::CLI::Launch::Execute::Fn` and
/// `Run::Lifecycle::Process::Orchestrate` call this with the same route
/// environment). `tauri.conf.prod.json` is not selected: the tracked
/// `tauri.conf.json` remains the base config and this override supplies the
/// release/dev `frontendDist` and resource map.
///
/// # Errors
///
/// Returns a refusal message when the working directory, the product
/// environment, or the `Host`/`Host_Entry` store reads fail, or when the
/// selected host row is absent. The caller refuses the build or run instead
/// of silently dropping `--config`.
pub(crate) fn Fn(
	Environment:&HashMap<String, String>,

	Icons:Option<&crate::Icon::Set::Struct>,
) -> Result<String, String> {
	let Cwd = std::env::current_dir().map_err(|Cause| {
		format!("TauriConfigOverride: no working directory: {Cause}")
	})?;

	// The generated route profile descriptor owns the compiler profile. The
	// resolved environment publishes that generated name as `LandBundleProfile`
	// (from `Build::Contract::Decision::Env_Pairs`); `Profile` is accepted for
	// a caller that names the profile directly. Only a custom profile without
	// a descriptor falls back to the name/`NODE_ENV` heuristic. One shared
	// predicate keeps this override, the export tier and the Rest build stage
	// on the same answer.
	let Release =
		crate::Build::Resolution::Profile_Descriptor::Environment_Is_Release(
			Environment,
		);

	let Resolved =
		crate::Codegen::Product::Environment::WithProduction::Fn(&Cwd, Release)
			.map_err(|Cause| {
				format!("TauriConfigOverride: product environment: {Cause}")
			})?;

	let TierSchemeAssets = M!(Environment
		|> Key("TierSchemeAssets")
		|> Clone
		|> Or_Else(|| M!(Resolved |> Key("TierSchemeAssets") |> Clone))
		|> Or(String::from("Embedded")));

	let Variant = M!(Environment
		|> Key("Variant")
		|> Clone
		|> Or_Else(|| M!(Resolved |> Key("Variant") |> Clone))
		|> Default);

	let Product = M!(Environment
		|> Key("Product")
		|> Clone
		|> Or_Else(|| M!(Resolved |> Key("Product") |> Clone))
		|> Default);

	let LandPreset = M!(Environment
		|> Key("LandPreset")
		|> Clone
		|> Or_Else(|| M!(Resolved |> Key("LandPreset") |> Clone))
		|> Default);

	let mut Merged:bbtree::unsync::BBTreeMap<String, String> =
		Default::default();

	let _ = Merged.insert(String::from("TierSchemeAssets"), TierSchemeAssets);

	let _ = Merged.insert(String::from("Variant"), Variant);

	let _ = Merged.insert(String::from("Product"), Product);

	let _ = Merged.insert(String::from("LandPreset"), LandPreset);

	let BinaryName = Compositional::Environment::Manifest::Binary_Name::Fn(
		&Cwd.join("Element/Mountain/Cargo.toml"),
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
	});

	Blank_Before_Build(&mut Config);

	Apply_Icons(&mut Config, Icons);

	Ok(Config.to_string())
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

	Icons:Option<&crate::Icon::Set::Struct>,
) {
	if let Some(Icons) = Icons {
		Config["bundle"]["icon"] = serde_json::json!(Icons.Bundle);

		Config["app"]["trayIcon"] = serde_json::json!({
			"iconPath": Icons.Tray,
		});
	}
}

#[cfg(test)]
mod tests {
	use std::path::PathBuf;

	use super::{Apply_Icons, Blank_Before_Build};
	use crate::Icon::{Set::Struct as IconSet, Variant::Enum as IconVariant};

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
}

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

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
	Runtime::{
		Command::Stream,
		Error::{Enum, Result::Type},
	},
};
use self::Fn as TauriConfigOverride;
