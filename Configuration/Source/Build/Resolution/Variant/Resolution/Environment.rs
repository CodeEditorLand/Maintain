//! # Build::Resolution::Variant::Resolution::Environment: resolve the icon variant from one build environment
//!
//! ## Contract
//!
//! - `Fn(Environment) -> Icon::Variant::IconVariant`: when `IconVariant` is
//!   already published use `Icon::Variant::Of_Environment`; otherwise a
//!   generated `LandBundleProfile` descriptor owns the icon key and only a
//!   custom profile falls back to the environment/flavour resolution.
//! - `MUST` keep the descriptor lookup in
//!   `Build::Resolution::Profile_Descriptor` and the icon spelling in
//!   `Icon::Variant`; this owner only composes them.
//!
//! ## Limits
//!
//! - Pure environment read; never writes or resolves a profile.

/// Resolve the icon variant for one build environment.
pub fn Fn(
	Environment: &BBTreeMap<String, String>,
) -> ::Icon::Variant::IconVariant {
	match Environment.get("IconVariant") {
		Some(_) => ::Icon::Variant::IconVariant::Of_Environment(Environment),

		None => {
			Environment
				.get("LandBundleProfile")
				.and_then(|Name| {
					crate::Build::Resolution::Profile_Descriptor::Icon_Of_Profile(Name)
				})
				.and_then(::Icon::Variant::IconVariant::From_Key)
				.unwrap_or_else(|| {
					::Icon::Variant::IconVariant::Of_Environment(Environment)
				})
		},
	}
}

use bbtree::unsync::BBTreeMap;
