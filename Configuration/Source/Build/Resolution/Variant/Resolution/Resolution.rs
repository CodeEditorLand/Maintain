//! # Build::Resolution::Variant::Resolution::Resolution: One resolved variant, ready for the build to consume.

/// One resolved variant, ready for the build to consume.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The canonical shell name.
	pub Variant:String,

	/// The shell page relative to the Land root.
	pub Shell:String,

	/// The workbench entry relative to the Land root.
	pub Workbench:String,

	/// The selected flavor overlays, in application order.
	pub Flavor:Vec<String>,

	/// The resolved environment the build receives.
	pub Environment:BBTreeMap<String, String>,

	/// The resolved `Tier*` table, sorted by key.
	pub Tiers:BBTreeMap<String, String>,

	/// The stable digest of the resolved flavor.
	pub Digest:String,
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
use self::Struct as Resolution;
