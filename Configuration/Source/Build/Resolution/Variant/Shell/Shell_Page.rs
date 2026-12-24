//! # Build::Resolution::Variant::Shell::Shell_Page: The shell page a shell variant emits.

use std::path::{Path, PathBuf};
use bbtree::unsync::BBTreeMap;
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Shell_Page;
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
use crate::Build::Resolution::Variant::Shell::Apply_Shell::Fn as Apply_Shell;
use crate::Build::Resolution::Variant::Shell::Workbench_Entry::Fn as Workbench_Entry;
use crate::Build::Resolution::Variant::Shell::Digest_Of::Fn as Digest_Of;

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
