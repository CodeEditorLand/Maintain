//! # Build::Resolution::Variant::Flavor::Validate_Flavor: Reject mutually exclusive flavor overlays.

/// Reject mutually exclusive flavor overlays.
pub(crate) fn Fn(Selected:&[String]) -> Type<()> {
	let Chosen:Vec<&str> = Exclusive
		.iter()
		.copied()
		.filter(|Each| Selected.iter().any(|Name| Name == Each))
		.collect();

	if Chosen.len() > 1 {
		return Err(Enum::Refused(format!(
			"Conflicting flavor overlays: {} are mutually exclusive",
			Chosen.join(" + ")
		)));
	}

	Ok(())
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
use self::Fn as Validate_Flavor;
