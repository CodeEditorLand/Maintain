//! # Build::Resolution::Route::Profile::Is_Bundled_Profile: Whether a profile name carries the bundled pack (`*-bundled`).

/// Whether a profile name carries the bundled pack (`*-bundled`).
pub(crate) fn Fn(Name:&str) -> bool { Name.contains("bundled") }

use crate::Build::Resolution::Route::{
	Table::{
		Profile::TableProfile as Profile,
	},
};

use self::Fn as Is_Bundled_Profile;
