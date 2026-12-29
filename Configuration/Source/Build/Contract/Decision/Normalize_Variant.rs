//! # Build::Contract::Decision::Normalize_Variant: Validate and normalise an explicit `LandBundleVariant` override.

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

use std::collections::{BTreeMap, HashMap};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Contract::Decision::{
		Environment_Pairs::Fn as Environment_Pairs,
		Normalize_Mode::Fn as Normalize_Mode,
		Resolve::Fn as Resolve,
		Struct,
		Summary::Fn as Summary,
		Variant_Plan::Fn as Variant_Plan,
	},
};
use self::Fn as Normalize_Variant;
