//! # Build::Contract::Decision::Normalize_Mode: Validate and normalise an explicit `LandBundleMode` override.

use std::collections::{BTreeMap, HashMap};
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Normalize_Mode;
use crate::Build::Contract::Decision::Struct as Struct;
use crate::Build::Contract::Decision::Resolve::Fn as Resolve;
use crate::Build::Contract::Decision::Env_Pairs::Fn as Env_Pairs;
use crate::Build::Contract::Decision::Summary::Fn as Summary;
use crate::Build::Contract::Decision::Normalize_Variant::Fn as Normalize_Variant;
use crate::Build::Contract::Decision::Variant_Plan::Fn as Variant_Plan;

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
