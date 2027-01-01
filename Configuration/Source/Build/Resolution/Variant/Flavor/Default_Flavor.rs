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

use crate::Build::Resolution::Variant::{
	Resolution::{
		Resolution::ResolutionResolutionRow as Resolution,
	},
};

use self::Fn as Default_Flavor;
