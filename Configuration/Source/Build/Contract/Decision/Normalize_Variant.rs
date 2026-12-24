//! # Build::Contract::Decision::Normalize_Variant: Validate and normalise an explicit `LandBundleVariant` override.

use std::collections::{BTreeMap, HashMap};
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Normalize_Variant;
use crate::Build::Contract::Decision::Struct as Struct;
use crate::Build::Contract::Decision::Resolve::Fn as Resolve;
use crate::Build::Contract::Decision::Env_Pairs::Fn as Env_Pairs;
use crate::Build::Contract::Decision::Summary::Fn as Summary;
use crate::Build::Contract::Decision::Normalize_Mode::Fn as Normalize_Mode;
use crate::Build::Contract::Decision::Variant_Plan::Fn as Variant_Plan;

/// Validate and normalise an explicit `LandBundleVariant` override.
pub(crate) fn Fn(Value:&str) -> Type<String> {
	match Value.to_ascii_lowercase().as_str() {
		"electron" => Ok(String::from("electron")),

		"browser" => Ok(String::from("browser")),

		"workbench" => Ok(String::from("workbench")),

		"sessions" => Ok(String::from("sessions")),

		Other => {
			Err(Enum::Refused(format!(
				"LandBundleVariant `{Other}` is not `electron`, `browser`, \
			 `workbench` or `sessions`"
			)))
		},
	}
}
