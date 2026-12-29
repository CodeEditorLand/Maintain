//! # Build::Resolution::Variant::Flavor::Default_Flavor: The flavor overlays a shell variant selects when none are named.

/// The flavor overlays a shell variant selects when none are named.
pub(crate) fn Fn(Shell:&str) -> Vec<String> {
	match Shell {
		"Node" => vec!["NodeFirst".to_string()],

		"Mountain" | "Mountain/WebviewHost" => vec!["RustOnly".to_string()],

		"Electron" => vec!["Full".to_string()],

		"Bundled/Browser" | "Bundled/Electron" | "Bundled/Sessions"
		| "Bundled/Workbench" => {
			vec!["Full".to_string(), "Bundled".to_string()]
		},

		_ => Vec::new(),
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Resolution::Variant::{
		Flavor::{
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
			Workbench_Entry::Fn as Workbench_Entry,
		},
	},
};
use self::Fn as Default_Flavor;
