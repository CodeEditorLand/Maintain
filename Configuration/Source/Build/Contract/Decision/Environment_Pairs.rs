//! # Build::Contract::Decision::Environment_Pairs: The `LandBundle*` environment pairs for a resolved plan row.

/// The `LandBundle*` environment pairs for a resolved plan row.
pub fn Fn(Plan:&Struct) -> Vec<(&'static str, String)> {
	vec![
		("LandBundleMode", Plan.Mode.clone()),
		("LandBundleVariant", Plan.Variant.clone()),
		("LandBundleEntry", Plan.Entry.clone()),
		("LandBundleBase", Plan.Base.clone()),
		("LandBundleBuildID", Plan.BuildID.clone()),
		("LandBundleProfile", Plan.Profile.clone()),
		("LandBundleRoute", Plan.Route.clone()),
		(
			"LandBundleRelease",
			match Plan.Release {
				true => "true".to_string(),

				false => "false".to_string(),
			},
		),
		("LandBundleShims", Plan.Shims.join(" ")),
		("LandBundleOverlays", Plan.Overlays.join(" ")),
	]
}

use std::collections::{BTreeMap, HashMap};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Contract::Decision::{
		Normalize_Mode::Fn as Normalize_Mode,
		Normalize_Variant::Fn as Normalize_Variant,
		Resolve::Fn as Resolve,
		Struct,
		Summary::Fn as Summary,
		Variant_Plan::Fn as Variant_Plan,
	},
};
use self::Fn as Environment_Pairs;
