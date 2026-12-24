//! # Build::Contract::Decision::Env_Pairs: The `LandBundle*` environment pairs for a resolved plan row.

use std::collections::{BTreeMap, HashMap};
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Env_Pairs;
use crate::Build::Contract::Decision::Struct as Struct;
use crate::Build::Contract::Decision::Resolve::Fn as Resolve;
use crate::Build::Contract::Decision::Summary::Fn as Summary;
use crate::Build::Contract::Decision::Normalize_Mode::Fn as Normalize_Mode;
use crate::Build::Contract::Decision::Normalize_Variant::Fn as Normalize_Variant;
use crate::Build::Contract::Decision::Variant_Plan::Fn as Variant_Plan;

/// The `LandBundle*` environment pairs for a resolved plan row.
pub fn Fn(Plan:&Struct) -> Vec<(&'static str, String)> {
	vec![
		("LandBundleMode", Plan.Mode.clone()),
		("LandBundleVariant", Plan.Variant.clone()),
		("LandBundleEntry", Plan.Entry.clone()),
		("LandBundleBase", Plan.Base.clone()),
		("LandBundleBuildId", Plan.BuildId.clone()),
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
