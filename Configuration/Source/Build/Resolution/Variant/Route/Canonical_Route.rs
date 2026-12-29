//! # Build::Resolution::Variant::Route::Canonical_Route: Canonicalise a Wind route id (`R1`..`R43`) or preset name; `None` when it is

/// Canonicalise a Wind route id (`R1`..`R43`) or preset name; `None` when it is
/// neither.
pub fn Fn(Name:&str) -> Option<String> {
	let Trimmed = Name.trim();

	if let Some(Digits) = Trimmed.to_ascii_lowercase().strip_prefix('r') {
		if !Digits.is_empty()
			&& Digits.chars().all(|Each| Each.is_ascii_digit())
		{
			let Number:u32 = Digits.parse().ok()?;

			if (1..=43).contains(&Number) {
				return Some(format!("R{Number}"));
			}

			return None;
		}
	}

	Presets()
		.iter()
		.map(String::as_str)
		.find(|Each| Each.eq_ignore_ascii_case(Trimmed))
		.map(str::to_string)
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
			Presets::List as Presets,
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
use self::Fn as Canonical_Route;
