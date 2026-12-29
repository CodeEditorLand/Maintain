//! # Build::Resolution::Variant::Resolution::Print: Print the resolved variant, its entry points, tier table and flavor digest.

/// Print the resolved variant, its entry points, tier table and flavor digest.
pub fn Fn(Resolution:&Resolution) {
	println!("\nResolved Variant: {}", Resolution.Variant);

	println!("Shell: {}", Resolution.Shell);

	println!("Workbench: {}", Resolution.Workbench);

	println!(
		"Flavor: {}",
		(match Resolution.Flavor.is_empty() {
			true => "Default".to_string(),

			false => Resolution.Flavor.join("+"),
		})
	);

	println!("Flavor Digest: {}", Resolution.Digest);

	println!("Resolved Tiers:");

	for (Key, Value) in &Resolution.Tiers {
		println!("  {} = {}", Key, Value);
	}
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
use self::Fn as Print;
