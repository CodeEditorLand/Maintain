//! # Tools::TauriSurface::Profile::Render::PermissionTOML: render the app permission TOML for one profile's projected allow-list.
//!
//! ## Contract
//!
//! - `Fn`: Render the app permission TOML for one profile's projected allow-list.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Render the app permission TOML for one profile's projected allow-list.
///
/// The file defines only `[[permission]]` (no `[default]` aggregate, which
/// remains owned by `permissions/default.toml`), so the grant is inert until
/// the profile capability references `allow-mountain-commands-<profile>`.
pub fn Fn(
	Profile: &str,

	AllowedCommands: &[String],
) -> String {
	let Identifier = ProfilePermissionIdentifier(Profile);

	let mut WireNames = AllowedCommands.to_vec();

	WireNames.sort();

	WireNames.dedup();

	let mut Lines:Vec<String> = vec![
		format!("# Mountain app-level Tauri command permissions for profile `{Profile}`."),

		"#".to_string(),

		"# GENERATED FILE - do not edit by hand. Regenerate with:".to_string(),

		format!("#   {REGENERATE_COMMAND}"),

		"#".to_string(),

		"# Profile-exact projection: only application commands registered by".to_string(),

		"# `generate_handler!` and active under this profile's resolved Cargo".to_string(),

		"# features are listed. The opt-in profile capability references this".to_string(),

		"# identifier directly; the aggregate `default` permission is unchanged.".to_string(),

		"".to_string(),

		"[[permission]]".to_string(),

		format!("identifier = \"{Identifier}\""),

		format!(
			"description = \"Profile-exact allow-list for #[tauri::command] handlers active under the `{Profile}` Mountain feature set; generated from Configuration/Source/Binary/Main/Entry/Window/Build.rs.\""
		),

		"commands.allow = [".to_string(),
	];

	for Name in &WireNames {
		Lines.push(format!("\t\"{Name}\","));
	}

	Lines.push("]".to_string());

	Lines.push("".to_string());

	Lines.join("\n")
}

use crate::Tools::TauriSurface::Constant::Artifact::RegenerateCommand::Const as REGENERATE_COMMAND;
use crate::Tools::TauriSurface::Profile::Identifier::Permission::Fn as ProfilePermissionIdentifier;
