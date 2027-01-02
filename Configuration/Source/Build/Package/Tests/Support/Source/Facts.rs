//! # Build::Package::Tests::Support::Source::Facts: build one Tauri package source over a scratch directory

/// Build one Tauri package source over a scratch directory.
pub(crate) fn Fn(Temp: &Temp) -> Package_Source {
	Package_Source {
		Land_Root: Temp.Path.display().to_string(),

		Build_Kind: String::from("product"),

		Source: String::from("Tauri"),

		Variant: String::from("Bundled"),

		Flavor: String::from("Bundled"),

		Profile: String::from("debug-bundled"),

		Target: String::from("debug"),

		Commit: String::from("0123456789abcdef0123456789abcdef01234567"),

		Command: String::from(
			"Maintain Build --Profile debug-bundled -- --no-bundle",
		),

		Host: String::from("win-x64"),

		Package_Root: Temp.Path.display().to_string(),

		App_Root: Temp.Path.join("app").display().to_string(),

		Target_Dir: String::from("Target/debug"),

		Map_Kind: String::from("tauriResources"),

		Map: json!({
			"../Cocoon/Target/Bootstrap/Implementation/Cocoon":"Cocoon/Target/Bootstrap/Implementation/Cocoon"
		}),

		Destinations: vec![String::from(
			"Cocoon/Target/Bootstrap/Implementation/Cocoon",
		)],

		Executable: Some(Executable_Facts {
			Name: String::from("Mountain.exe"),

			Override: false,

			Source: None,
		}),

		Executable_Path: None,

		Node: Tauri_Node_Facts(),

		HTTP_Entrypoint: None,

		HTTP_Entrypoint_Present: false,

		Test: None,

		Notes: vec![String::from("fixture")],
	}
}

use serde_json::json;

use crate::Build::Package::Schema::{Executable_Facts, Package_Source};
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Node_Facts::Fn as Tauri_Node_Facts;
