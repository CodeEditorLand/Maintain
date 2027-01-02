//! # Tools::TauriSurface::Profile::Render::PermissionTOML: render the app permission TOML for one profile's projected allow-list.
//!
//! ## Contract
//!
//! - `Fn`: Render the app permission TOML for one profile's projected
//!   allow-list with `toml_edit`; the generated-file comment banner stays
//!   authored text and every table/array/value is serialized by `toml_edit`.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Render the app permission TOML for one profile's projected allow-list.
///
/// The file defines only `[[permission]]` (no `[default]` aggregate, which
/// remains owned by `permissions/default.toml`), so the grant is inert until
/// the profile capability references `allow-mountain-commands-<profile>`.
pub fn Fn(Profile: &str, AllowedCommands: &[String]) -> String {
	let Identifier = ProfilePermissionIdentifier(Profile);

	let mut WireNames = AllowedCommands.to_vec();

	WireNames.sort();

	WireNames.dedup();

	let Header = format!(
		"# Mountain app-level Tauri command permissions for profile `{Profile}`.\n\
		 #\n\
		 # GENERATED FILE - do not edit by hand. Regenerate with:\n\
		 #   {REGENERATE_COMMAND}\n\
		 #\n\
		 # Profile-exact projection: only application commands registered by\n\
		 # `generate_handler!` and active under this profile's resolved Cargo\n\
		 # features are listed. The opt-in profile capability references this\n\
		 # identifier directly; the aggregate `default` permission is unchanged.\n\n"
	);

	let mut Document = DocumentMut::new();

	let mut Permission = Table::new();

	Permission.insert("identifier", value(Identifier.as_str()));

	Permission.insert(
		"description",

		value(format!(
			"Profile-exact allow-list for #[tauri::command] handlers active under the `{Profile}` Mountain feature set; generated from Configuration/Source/Binary/Main/Entry/Window/Build.rs."
		)),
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

use toml_edit::{Array, ArrayOfTables, DocumentMut, Item, Table, value};

use crate::Tools::TauriSurface::{
	Constant::Artifact::RegenerateCommand::Const as REGENERATE_COMMAND,
	Profile::Identifier::Permission::Fn as ProfilePermissionIdentifier,
};
