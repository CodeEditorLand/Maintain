//! # Build::Resolution::Variant::Route::Presets: Wind route presets (the `LandRoute` names other than `R1`..`R43`); owned by

/// The authored fallback for Wind route presets (the `LandRoute` names other
/// than `R1`..`R43`); owned by `Build::Resolution::Route`.
pub const Const:&[&str] =
	crate::Build::Resolution::Route::Preset::Presets::Const;

/// The Wind route preset names, derived from Wind's `RoutePresets.ts` when
/// readable and otherwise the authored fallback.
pub fn List() -> &'static [String] {
	crate::Build::Resolution::Route::Preset::Presets::List()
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
use self::Const as Presets;
