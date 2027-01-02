//! # Tools::TauriSurface::Surface::Render::PermissionsTOML: render the generated app-permission TOML from the registered commands.
//!
//! ## Contract
//!
//! - `Fn`: Render the generated app-permission TOML from the registered commands.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Render the generated app-permission TOML from the registered commands.
pub fn Fn(Commands: &[RegisteredCommand]) -> String {
	let WireNames = Commands
		.iter()
		.map(|Each| Each.Wire.clone())
		.collect::<BBTreeSet<_>>()
		.into_iter()
		.collect::<Vec<_>>();

	let mut Lines:Vec<String> = vec![
		"# Mountain app-level Tauri command permissions.".to_string(),
		"#".to_string(),
		"# GENERATED FILE - do not edit by hand. Regenerate with:".to_string(),
		format!("#   {REGENERATE_COMMAND}"),
		"#".to_string(),
		"# Source of truth: the `generate_handler![...]` block in".to_string(),
		"# `Element/Mountain/Configuration/Source/Binary/Main/Entry/Window/Build.rs`."
			.to_string(),
		"# The generator resolves each registered handler to its `#[tauri::command]`"
			.to_string(),
		"# definition and uses the wire name (`rename = \"...\"` when present, the"
			.to_string(),
		"# Rust fn name otherwise). `#[cfg(feature = ...)]`-gated handlers are listed"
			.to_string(),
		"# unconditionally: an allow entry for a command absent from the current"
			.to_string(),
		"# build is inert, and listing it keeps feature-enabled builds working."
			.to_string(),
		"# Tauri's ACL matches wire names verbatim (`commands.allow`)."
			.to_string(),
		"#".to_string(),
		"# The aggregate `default` permission set is what `capabilities/default.json`"
			.to_string(),
		"# references via the bare \"default\" entry.".to_string(),
		"".to_string(),
		"[default]".to_string(),
		"description = \"Allow every Mountain app-defined Tauri command from any window served by the localhost plugin.\""
			.to_string(),
		"permissions = [\"allow-mountain-commands\"]".to_string(),
		"".to_string(),
		"[[permission]]".to_string(),
		"identifier = \"allow-mountain-commands\"".to_string(),
		"description = \"Aggregate allow-list for every #[tauri::command] registered by Mountain; generated from Configuration/Source/Binary/Main/Entry/Window/Build.rs.\""
			.to_string(),
		"commands.allow = [".to_string(),
	];

	for Name in &WireNames {
		Lines.push(format!("\t\"{Name}\","));
	}

	Lines.push("]".to_string());

	Lines.push("".to_string());

	Lines.join("\n")
}

use bbtree::unsync::BBTreeSet;

use crate::Tools::TauriSurface::Command::Row::RegisteredCommand::Struct as RegisteredCommand;
use crate::Tools::TauriSurface::Constant::Artifact::RegenerateCommand::Const as REGENERATE_COMMAND;
