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

		Environment.get(Common::Domain::Route::Environment::Route).map(String::as_str).unwrap_or("")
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

use std::{
	fmt::Write as _,
};

use bbtree::unsync::BBTreeMap;

use crate::Build::Resolution::Variant::{
	Resolution::{
		Resolution::ResolutionResolutionRow as Resolution,
	},
};

use self::Fn as Digest_Of;
