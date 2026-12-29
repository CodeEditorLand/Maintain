//! # Build::Contract::Decision::Normalize_Mode: Validate and normalise an explicit `LandBundleMode` override.

/// Validate and normalise an explicit `LandBundleMode` override.
pub(crate) fn Fn(Value:&str) -> Type<String> {
	match Value.to_ascii_lowercase().as_str() {
		"bundled" => Ok(String::from("bundled")),

		"modules" => Ok(String::from("modules")),

		Other => {
			Err(Enum::Refused(format!(
				"LandBundleMode `{Other}` is not `bundled` or `modules`"
			)))
		},
	}
}

use std::collections::{BTreeMap, HashMap};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Contract::Decision::{
		Environment_Pairs::Fn as Environment_Pairs,
		Normalize_Variant::Fn as Normalize_Variant,
		Resolve::Fn as Resolve,
		Struct,
		Summary::Fn as Summary,
		Variant_Plan::Fn as Variant_Plan,
	},
};
use self::Fn as Normalize_Mode;
