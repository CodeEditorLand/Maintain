//! # Build::Transaction::Mountain::Tauri::Ensure_Extensions_Manifest: Refuse a missing `extensions.manifest.json` before `tauri_build::build()`

/// Refuse a missing `extensions.manifest.json` before `tauri_build::build()`
/// validates resource paths.
///
/// The manifest is a `Rest server` artefact: Rest writes it into its tree from
/// the extensions it placed. A consumer does not fabricate a stub into another
/// Element's `Target` - that hides a missing producer run behind an empty list
/// and makes the two owners disagree. The build stops by name instead, naming
/// the producer to run.
///
/// # Panics
///
/// Panics when no Tauri `Host_Entry` places `extensions.manifest.json` or when
/// the manifest file does not exist at its resolved path.
pub(crate) fn Fn() {

	let Entries = Store::Interface::Host::Declaration::Entry::Defaults();

	let Entry = M!(Let_Some(
		Entries.iter().find(|Each| {
			Each.Host == "Tauri" && Each.To == "extensions.manifest.json"
		}),

		Entry,

		{
			panic!(
				"no Tauri Host_Entry places extensions.manifest.json in the \
				 compiled-in host facts"
			);
		}
	));

	let Manifest = std::path::PathBuf::from(
		crate::Build::Resolution::Host::Resource_Key::Fn(&Entry.From),
	);

	if !Manifest.exists() {
		panic!(
			"extensions.manifest.json is missing at {}: run `Rest server` (or \
			 `Maintain Build`) before building Mountain; the build does not \
			 fabricate a stub into another Element's Target",
			Manifest.display()
		);
	}
}

use std::{
	fs::read_to_string,
	path::{Path, PathBuf},
};

use serde::Serialize;

use serde_json::Value;

use Compositional::Build::Build::Struct as Build;

use self::Fn as Ensure_Extensions_Manifest;

use crate::Build::Transaction::Mountain::{
	Pipeline::{
		Emit_Route_Features::Fn as Emit_Route_Features,
		Generated::Fn as Generated,
		Out::Fn as Out,
		Require_Fact::Fn as Require_Fact,
		Run::Fn as Run,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
	Tauri::{
		Configure_Tauri::Fn as Configure_Tauri,
		Copy_Or_Replace::Fn as Copy_Or_Replace,
		Materialize_Static_Application_At::Fn as Materialize_Static_Application_At,
		Prepare_Frontend::Fn as Prepare_Frontend,
	},
};
