//! # Build::Resolution::Variant::Resolution::Default_Profile: The default build profile for a shell variant.

/// The default build profile for a shell variant.
pub fn Fn(Shell:&str) -> String {

	match Shell {
		"Browser" | "BrowserProxy" | "Node" => "debug".to_string(),

		"Electron" => "debug-electron".to_string(),

		_ => "debug-mountain".to_string(),
	}
}

use crate::Build::Resolution::Variant::{
	Resolution::{
		Resolution::ResolutionResolutionRow as Resolution,
	},
};

use self::Fn as Default_Profile;
