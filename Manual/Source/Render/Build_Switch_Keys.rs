//! # Manual::Render::Build_Switch_Keys: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Build_Switch_Keys` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Environment: &BBTreeMap<String, String>) -> Vec<String> {
	const Order: &[&str] = &[
		Common::Domain::Route::Environment::Route,
		"LandPreset",
		"Variant",
		"Product",
		"Pack",
		"Boot",
		"IconVariant",
		"NODE_ENV",
		"NODE_VERSION",
		"NODE_OPTIONS",
		"Bundle",
		"Clean",
		"Compile",
		"Debug",
		"RUST_LOG",
		"ProductFlavor",
		"LandBundleMode",
		"LandBundleVariant",
		"Browser",
		"BrowserProxy",
		"Electron",
		"Mountain",
		"Wind",
		"Compiler",
	];

	Order
		.iter()
		.filter(|Key| Environment.contains_key(**Key))
		.map(|Key| (*Key).to_string())
		.collect()
}

use bbtree::unsync::BBTreeMap;
