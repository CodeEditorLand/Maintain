//! # Build::Resolution::Variant::Shell::Digest_Of: The stable digest of the resolved flavor: entries, overlays and tiers.

/// The stable digest of the resolved flavor: entries, overlays and tiers.
pub(crate) fn Fn(
	Shell:&str,

	ShellPage:&str,

	Workbench:&str,

	Flavor:&[String],

	Environment:&BBTreeMap<String, String>,

	Tiers:&BBTreeMap<String, String>,
) -> String {
	let mut Canonical = String::new();

	let _ = write!(Canonical, "Variant={Shell}\n");

	let _ = write!(
		Canonical,
		"LandRoute={}\n",
		Environment.get("LandRoute").map(String::as_str).unwrap_or("")
	);

	let _ = write!(Canonical, "Shell={ShellPage}\n");

	let _ = write!(Canonical, "Workbench={Workbench}\n");

	let _ = write!(Canonical, "Flavor=");
	for (Index, Each) in Flavor.iter().enumerate() {
		if Index > 0 {
			Canonical.push('+');
		}
		Canonical.push_str(Each);
	}
	Canonical.push('\n');

	for Key in ["Pack", "Boot", "ProductFlavor"] {
		let _ = write!(
			Canonical,
			"{Key}={}\n",
			Environment.get(Key).map(String::as_str).unwrap_or("")
		);
	}

	for (Key, Value) in Tiers {
		let _ = write!(Canonical, "{Key}={Value}\n");
	}

	Projective::File::Digest_Of::Fn(&Canonical)
}

use std::fmt::Write as _;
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
			Presets::Const as Presets,
			Route_Env::Fn as Route_Env,
			Route_Of::Fn as Route_Of,
			Shells::Fn as Shells,
		},
		Shell::{
			Apply_Shell::Fn as Apply_Shell,
			Shell_Page::Fn as Shell_Page,
			Workbench_Entry::Fn as Workbench_Entry,
		},
	},
};
use self::Fn as Digest_Of;
