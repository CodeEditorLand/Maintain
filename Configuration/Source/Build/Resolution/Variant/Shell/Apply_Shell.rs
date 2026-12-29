//! # Build::Resolution::Variant::Shell::Apply_Shell: Apply the shell's workbench flags, pack selection, `Variant` and

/// Apply the shell's workbench flags, pack selection, `Variant` and
/// `LandRoute`.
pub fn Fn(Shell:&str, Environment:&mut BBTreeMap<String, String>) {
	for Key in [
		"Browser",
		"BrowserProxy",
		"Electron",
		"Mountain",
		"Wind",
		"Pack",
		"Boot",
		"LandRoute",
	] {
		Environment.remove(Key);
	}

	let (Workbench, Pack, Boot) = match Shell {
		"Browser" => ("Browser", None, false),

		"BrowserProxy" => ("BrowserProxy", None, false),

		"Electron" => ("Electron", None, false),

		"Mountain" => ("Mountain", None, false),

		"Node" => ("Browser", None, false),

		"Bundled/Browser" => ("Browser", Some("browser"), true),

		"Bundled/Electron" => ("Electron", Some("electron"), true),

		"Bundled/Sessions" => ("Browser", Some("sessions"), true),

		"Bundled/Workbench" => ("Mountain", Some("workbench"), true),

		"Mountain/WebviewHost" => ("Mountain", None, false),

		_ => ("Mountain", None, false),
	};

	match Workbench {
		"Browser" => {
			Environment.insert("Browser".to_string(), "true".to_string());
		},

		"BrowserProxy" => {
			Environment.insert("Browser".to_string(), "true".to_string());

			Environment.insert("BrowserProxy".to_string(), "true".to_string());
		},

		"Electron" => {
			Environment.insert("Electron".to_string(), "true".to_string());
		},

		"Mountain" => {
			Environment.insert("Mountain".to_string(), "true".to_string());
		},

		_ => {},
	}

	Environment.insert("Variant".to_string(), Shell.to_string());

	Environment.insert("LandRoute".to_string(), Route_Of(Shell).to_string());

	Environment.insert("Pack".to_string(), Pack.unwrap_or("").to_string());

	Environment.insert(
		"Boot".to_string(),
		match Boot {
			true => "true".to_string(),

			false => "false".to_string(),
		},
	);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Resolution::Variant::{
		Flavor::{
			Default_Flavor::Fn as Default_Flavor,
			Exclusive::Const as Exclusive,
			Find_Shell::Fn as Find_Shell,
			Flavors::Const as Flavors,
			Looks_Like_Flavor::Fn as Looks_Like_Flavor,
			Parse_Flavor::Fn as Parse_Flavor,
			Validate_Flavor::Fn as Validate_Flavor,
		},
		Overlay::{Apply_Overlay::Fn as Apply_Overlay, Unquote::Fn as Unquote},
		Resolution::{
			Default_Profile::Fn as Default_Profile,
			Print::Fn as Print,
			Resolution::Struct as Resolution,
			Resolve::Fn as Resolve,
		},
		Route::{
			Canonical_Route::Fn as Canonical_Route,
			Presets::Const as Presets,
			Route_Env::Fn as Route_Env,
			Route_Of::Fn as Route_Of,
			Shells::Fn as Shells,
		},
		Shell::{
			Digest_Of::Fn as Digest_Of,
			Shell_Page::Fn as Shell_Page,
			Workbench_Entry::Fn as Workbench_Entry,
		},
	},
};
use self::Fn as Apply_Shell;
