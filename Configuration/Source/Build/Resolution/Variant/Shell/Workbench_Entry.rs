//! # Build::Resolution::Variant::Shell::Workbench_Entry: The workbench entry a shell variant compiles.

/// The workbench entry a shell variant compiles.
pub(crate) fn Fn(Shell:&str) -> String {
	(match Shell {
		"Browser" => "Element/Sky/Source/Workbench/Browser.astro",

		"BrowserProxy" => {
			"Element/Sky/Source/Workbench/BrowserProxy/Layout.astro"
		},

		"Electron" => "Element/Sky/Source/Workbench/Electron/Layout.astro",

		"Mountain" => "Element/Sky/Source/Workbench/Mountain.astro",

		"Node" => "Element/Sky/Source/Workbench/Default.astro",

		"Bundled/Browser" => {
			"Element/Sky/Source/Workbench/Bundled/Browser/Entry.ts"
		},

		"Bundled/Electron" => {
			"Element/Sky/Source/Workbench/Bundled/Electron/Entry.ts"
		},

		"Bundled/Sessions" => {
			"Element/Sky/Source/Workbench/Bundled/Sessions/Entry.ts"
		},

		"Bundled/Workbench" => {
			"Element/Sky/Source/Workbench/Bundled/Workbench/Entry.ts"
		},

		"Mountain/WebviewHost" => {
			"Element/Sky/Source/Shell/Mountain/WebviewHost.astro"
		},

		_ => "Element/Sky/Source/Workbench/Mountain.astro",
	})
	.to_string()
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
			Apply_Shell::Fn as Apply_Shell,
			Digest_Of::Fn as Digest_Of,
			Shell_Page::Fn as Shell_Page,
		},
	},
};
use self::Fn as Workbench_Entry;
