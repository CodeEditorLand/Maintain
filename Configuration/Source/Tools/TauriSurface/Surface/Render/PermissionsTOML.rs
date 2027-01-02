//! # Tools::TauriSurface::Surface::Render::PermissionsTOML: render the generated app-permission TOML from the registered commands.
//!
//! ## Contract
//!
//! - `Fn`: Render the generated app-permission TOML from the registered
//!   commands with `toml_edit`; the generated-file comment banner stays
//!   authored text and every table/array/value is serialized by `toml_edit`.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Render the generated app-permission TOML from the registered commands.
pub fn Fn(Commands: &[RegisteredCommand]) -> String {
	let WireNames = Commands
		.iter()
		.map(|Each| Each.Wire.clone())
		.collect::<BBTreeSet<_>>()
		.into_iter()
		.collect::<Vec<_>>();

	let Header = format!(
		"# Mountain app-level Tauri command permissions.\n\
		 #\n\
		 # GENERATED FILE - do not edit by hand. Regenerate with:\n\
		 #   {REGENERATE_COMMAND}\n\
		 #\n\
		 # Source of truth: the `generate_handler![...]` block in\n\
		 # `Element/Mountain/Configuration/Source/Binary/Main/Entry/Window/Build.rs`.\n\
		 # The generator resolves each registered handler to its `#[tauri::command]`\n\
		 # definition and uses the wire name (`rename = \"...\"` when present, the\n\
		 # Rust fn name otherwise). `#[cfg(feature = ...)]`-gated handlers are listed\n\
		 # unconditionally: an allow entry for a command absent from the current\n\
		 # build is inert, and listing it keeps feature-enabled builds working.\n\
		 # Tauri's ACL matches wire names verbatim (`commands.allow`).\n\
		 #\n\
		 # The aggregate `default` permission set is what `capabilities/default.json`\n\
		 # references via the bare \"default\" entry.\n\n"
	);

	let mut Document = DocumentMut::new();

	let mut Default = Table::new();

	Default.insert(
		"description",

		value("Allow every Mountain app-defined Tauri command from any window served by the localhost plugin."),
	);

	let mut Aggregate = Array::new();

	Aggregate.push("allow-mountain-commands");

	Default.insert("permissions", value(Aggregate));

	Document.insert("default", Item::Table(Default));

	let mut Permission = Table::new();

	Permission.insert("identifier", value("allow-mountain-commands"));

	Permission.insert(
		"description",

		value("Aggregate allow-list for every #[tauri::command] registered by Mountain; generated from Configuration/Source/Binary/Main/Entry/Window/Build.rs."),
	);

	let mut Allow = Array::new();

	for Name in &WireNames {
		Allow.push(Name.as_str());
	}

	let mut Commands = Table::new();

	Commands.set_dotted(true);

	Commands.insert("allow", value(Allow));

	Permission.insert("commands", Item::Table(Commands));

	let mut Permissions = ArrayOfTables::new();

	Permissions.push(Permission);

	Document.insert("permission", Item::ArrayOfTables(Permissions));

	format!("{Header}{Document}")
}

use bbtree::unsync::BBTreeSet;

use toml_edit::{Array, ArrayOfTables, DocumentMut, Item, Table, value};

use crate::Tools::TauriSurface::{
	Command::Row::RegisteredCommand::Struct as RegisteredCommand,
	Constant::Artifact::RegenerateCommand::Const as REGENERATE_COMMAND,
};
