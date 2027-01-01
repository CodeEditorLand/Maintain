//! # Build::Contract::Decision::Normalize_Variant: Validate and normalise an explicit `LandBundleVariant` override.

/// Validate and normalise an explicit `LandBundleVariant` override.
pub(crate) fn Fn(Value:&str) -> ErrorResultType<String> {

	match Value.to_ascii_lowercase().as_str() {
		"electron" => Ok(String::from("electron")),

		"browser" => Ok(String::from("browser")),

		"workbench" => Ok(String::from("workbench")),

		"sessions" => Ok(String::from("sessions")),

		Other => {
			Err(RuntimeErrorEnum::Refused(format!(
				"LandBundleVariant `{Other}` is not `electron`, `browser`, \
			 `workbench` or `sessions`"
			)))
		},
	}
}

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use self::Fn as Normalize_Variant;
