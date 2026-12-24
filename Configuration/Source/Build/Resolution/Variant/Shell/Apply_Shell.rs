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
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Apply_Shell;
use crate::Build::Resolution::Variant::Route::Shells::Fn as Shells;
use crate::Build::Resolution::Variant::Route::Presets::Const as Presets;
use crate::Build::Resolution::Variant::Route::Route_Of::Fn as Route_Of;
use crate::Build::Resolution::Variant::Route::Canonical_Route::Fn as Canonical_Route;
use crate::Build::Resolution::Variant::Route::Route_Env::Fn as Route_Env;
use crate::Build::Resolution::Variant::Flavor::Exclusive::Const as Exclusive;
use crate::Build::Resolution::Variant::Flavor::Flavors::Const as Flavors;
use crate::Build::Resolution::Variant::Flavor::Find_Shell::Fn as Find_Shell;
use crate::Build::Resolution::Variant::Flavor::Looks_Like_Flavor::Fn as Looks_Like_Flavor;
use crate::Build::Resolution::Variant::Flavor::Parse_Flavor::Fn as Parse_Flavor;
use crate::Build::Resolution::Variant::Flavor::Default_Flavor::Fn as Default_Flavor;
use crate::Build::Resolution::Variant::Flavor::Validate_Flavor::Fn as Validate_Flavor;
use crate::Build::Resolution::Variant::Resolution::Resolution::Struct as Resolution;
use crate::Build::Resolution::Variant::Resolution::Resolve::Fn as Resolve;
use crate::Build::Resolution::Variant::Resolution::Print::Fn as Print;
use crate::Build::Resolution::Variant::Resolution::Default_Profile::Fn as Default_Profile;
use crate::Build::Resolution::Variant::Overlay::Apply_Overlay::Fn as Apply_Overlay;
use crate::Build::Resolution::Variant::Overlay::Unquote::Fn as Unquote;
use crate::Build::Resolution::Variant::Shell::Workbench_Entry::Fn as Workbench_Entry;
use crate::Build::Resolution::Variant::Shell::Shell_Page::Fn as Shell_Page;
use crate::Build::Resolution::Variant::Shell::Digest_Of::Fn as Digest_Of;
