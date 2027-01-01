//! # Build::Resolution::Variant::Flavor::Find_Shell: Find a shell name case-insensitively.

/// Find a shell name case-insensitively.
pub(crate) fn Fn(Name:&str) -> Option<&'static str> {

	Shells()
		.iter()
		.map(String::as_str)
		.find(|Each| Each.eq_ignore_ascii_case(Name))
}

use crate::Build::Resolution::Variant::{
	Resolution::{
		Resolution::ResolutionResolutionRow as Resolution,
	},
	Route::{
		Shells::Fn as Shells,
	},
};

use self::Fn as Find_Shell;
