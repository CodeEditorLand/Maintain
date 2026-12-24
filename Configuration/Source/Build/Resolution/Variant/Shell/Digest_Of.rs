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

	Canonical.push_str(&format!("Variant={Shell}\n"));

	Canonical.push_str(&format!(
		"LandRoute={}\n",
		Environment.get("LandRoute").map(String::as_str).unwrap_or("")
	));

	Canonical.push_str(&format!("Shell={ShellPage}\n"));

	Canonical.push_str(&format!("Workbench={Workbench}\n"));

	Canonical.push_str(&format!("Flavor={}\n", Flavor.join("+")));

	for Key in ["Pack", "Boot", "ProductFlavor"] {
		Canonical.push_str(&format!(
			"{Key}={}\n",
			Environment.get(Key).map(String::as_str).unwrap_or("")
		));
	}

	for (Key, Value) in Tiers {
		Canonical.push_str(&format!("{Key}={Value}\n"));
	}

	Projective::File::Digest_Of::Fn(&Canonical)
}

use std::path::{Path, PathBuf};
use bbtree::unsync::BBTreeMap;
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Digest_Of;
use crate::Build::Resolution::Variant::Route::Shells::Fn as Shells;
use crate::Build::Resolution::Variant::Route::Presets::Const as Presets;
use crate::Build::Resolution::Variant::Route::Route_Of::Fn as Route_Of;
use crate::Build::Resolution::Variant::Route::Canonical_Route::Fn as Canonical_Route;
use crate::Build::Resolution::Variant::Route::Route_Env::Fn as Route_Env;
use crate::Build::Resolution::Variant::Flavor::Exclusive::Const as Exclusive;
use crate::Build::Resolution::Variant::Flavor::Flavors::Const as Flavors;
use crate::Build::Resolution::Variant::Flavor::Find_Shell::Fn as Find_Shell;
use crate::Build::Resolution::Variant::Flavor::Looks_Like_Flavor::Fn as Looks_Like_Flavor;
use crate::Build::Resolution::Variant::Flavor::Parse_Flavor::Fn as Parse_Flavor;
use crate::Build::Resolution::Variant::Flavor::Default_Flavor::Fn as Default_Flavor;
use crate::Build::Resolution::Variant::Flavor::Validate_Flavor::Fn as Validate_Flavor;
use crate::Build::Resolution::Variant::Resolution::Resolution::Struct as Resolution;
use crate::Build::Resolution::Variant::Resolution::Resolve::Fn as Resolve;
use crate::Build::Resolution::Variant::Resolution::Print::Fn as Print;
use crate::Build::Resolution::Variant::Resolution::Default_Profile::Fn as Default_Profile;
use crate::Build::Resolution::Variant::Overlay::Apply_Overlay::Fn as Apply_Overlay;
use crate::Build::Resolution::Variant::Overlay::Unquote::Fn as Unquote;
use crate::Build::Resolution::Variant::Shell::Apply_Shell::Fn as Apply_Shell;
use crate::Build::Resolution::Variant::Shell::Workbench_Entry::Fn as Workbench_Entry;
use crate::Build::Resolution::Variant::Shell::Shell_Page::Fn as Shell_Page;
