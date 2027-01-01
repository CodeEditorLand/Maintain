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

use crate::Build::Resolution::Variant::{
	Resolution::{
		Resolution::ResolutionResolutionRow as Resolution,
	},
};

use self::Fn as Print;
