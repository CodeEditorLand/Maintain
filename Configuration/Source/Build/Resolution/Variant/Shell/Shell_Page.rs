//! # Build::Resolution::Variant::Shell::Shell_Page: The shell page a shell variant emits.

/// The shell page a shell variant emits.
pub(crate) fn Fn(Shell:&str) -> String {
	(match Shell {
		"Browser" => "Element/Sky/Source/Shell/Browser.astro",

		"BrowserProxy" => "Element/Sky/Source/Shell/BrowserProxy.astro",

		"Electron" => "Element/Sky/Source/Shell/Electron.astro",

		"Mountain" => "Element/Sky/Source/Shell/Mountain.astro",

		"Node" => "Element/Sky/Source/Shell/Node.astro",

		"Bundled/Browser" => "Element/Sky/Source/Shell/Bundled/Browser.astro",

		"Bundled/Electron" => "Element/Sky/Source/Shell/Bundled/Electron.astro",

		"Bundled/Sessions" => "Element/Sky/Source/Shell/Bundled/Sessions.astro",

		"Bundled/Workbench" => {
			"Element/Sky/Source/Shell/Bundled/Workbench.astro"
		},

		"Mountain/WebviewHost" => {
			"Element/Sky/Source/Shell/Mountain/WebviewHost.astro"
		},

		_ => "Element/Sky/Source/Shell/Mountain.astro",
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
			Workbench_Entry::Fn as Workbench_Entry,
		},
	},
};
use self::Fn as Shell_Page;
