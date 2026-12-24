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
///
/// The override is the single effective host shape for both `Maintain Build`
/// and `Maintain Run` (`Run::Setup::CLI::Launch::Execute::Fn` and `Run::Lifecycle::Process::Orchestrate`
/// call this with the same route environment). `tauri.conf.prod.json` is not
/// selected: the tracked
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

	let NodeEnv = M!(Environment
		|> Key("NODE_ENV")
		|> Map(|Each| Each.as_str())
		|> Default);

	let ProfileName = M!(Environment
		|> Key("Profile")
		|> Map(|Each| Each.as_str())
		|> Default);

	let Resolved = crate::Codegen::Product::Environment::WithProduction::Fn(
		&Cwd,
		NodeEnv == "production"
			|| ProfileName.contains("release")
			|| ProfileName.contains("Release"),
	)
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

	let WorkbenchRoute = crate::Build::Resolution::Host::Workbench_Route::Fn(&BinaryName);

	let Resolution = crate::Build::Resolution::Host::Resolve::Fn(&Merged, &WorkbenchRoute)
		.map_err(|Cause| format!("TauriConfigOverride: {Cause}"))?;

	let mut Resources = serde_json::Map::new();

	for (Key, To) in Resolution.Resources {
		Resources.insert(Key, serde_json::Value::String(To));
	}

	let mut Config = serde_json::json!({
		"build": { "frontendDist": Resolution.FrontendDist },
		"bundle": { "resources": serde_json::Value::Object(Resources) },
	});

	Apply_Icons(&mut Config, Icons);

	Ok(Config.to_string())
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

	use super::Apply_Icons;

	use crate::Icon::{
		Set::Struct as IconSet,
		Variant::Enum as IconVariant,
	};

	#[test]
	fn icon_override_carries_bundle_and_tray_paths() {
		let mut Config = serde_json::json!({
			"build": {},
			"bundle": { "resources": {} },
		});

		let Icons = IconSet {
			Variant:IconVariant::RustOnly,

			Directory:PathBuf::new(),

			Files:Vec::new(),

			Bundle:vec![String::from(
				"Target/Icon/rustonly/32x32.png",
			)],

			Tray:String::from("Target/Icon/rustonly/icon.png"),
		};

		Apply_Icons(&mut Config, Some(&Icons));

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
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::{
		Command::Stream,
		Error::{Enum, Result::Type},
	},
};

use self::Fn as TauriConfigOverride;
use crate::Build::Driver::CLI::Resolve::VariantBuild::Fn as VariantBuild;
use crate::Build::Driver::CLI::Resolve::Dispatch::Fn as Dispatch;
use crate::Build::Driver::CLI::Resolve::Build::Fn as Build;
use crate::Build::Driver::CLI::Size::Size::Fn as Size;
use crate::Build::Driver::CLI::Size::Dir_Bytes::Fn as Dir_Bytes;
use crate::Build::Driver::CLI::Environment::Relevant::Fn as Relevant;
use crate::Build::Driver::CLI::Environment::Featureless_Defaults::Fn as Featureless_Defaults;
use crate::Build::Driver::CLI::Environment::Publish_Environment::Fn as Publish_Environment;
use crate::Build::Driver::CLI::Environment::Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend;
use crate::Build::Driver::CLI::Environment::Web::Fn as Web;
use crate::Build::Driver::CLI::Stage::Server::Fn as Server;
use crate::Build::Driver::CLI::Stage::Prepare::Fn as Prepare;
use crate::Build::Driver::CLI::Compile::Compile_Cocoon::Fn as Compile_Cocoon;
use crate::Build::Driver::CLI::Compile::Compile_Wind::Fn as Compile_Wind;
use crate::Build::Driver::CLI::Compile::Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest;
use crate::Build::Driver::CLI::Compile::Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources;
use crate::Build::Driver::CLI::Compile::Wind_IPC_Digest::Fn as Wind_IPC_Digest;
use crate::Build::Driver::CLI::Producer::Rest_Producer::Struct as Rest_Producer;
use crate::Build::Driver::CLI::Stage::Execute::Fn as Execute;
use crate::Build::Driver::CLI::Stage::Stage_Sidecar::Fn as Stage_Sidecar;
use crate::Build::Driver::CLI::Resolve::Route_Profiles::Fn as Route_Profiles;
use crate::Build::Driver::CLI::Resolve::Route_Show::Fn as Route_Show;
