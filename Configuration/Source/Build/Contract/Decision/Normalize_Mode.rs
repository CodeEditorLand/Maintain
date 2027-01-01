//! # Build::Contract::Decision::Normalize_Mode: Validate and normalise an explicit `LandBundleMode` override.

/// Validate and normalise an explicit `LandBundleMode` override.
pub(crate) fn Fn(Value:&str) -> ErrorResultType<String> {

	match Value.to_ascii_lowercase().as_str() {
		"bundled" => Ok(String::from("bundled")),

		"modules" => Ok(String::from("modules")),

		Other => {
			Err(RuntimeErrorEnum::Refused(format!(
				"LandBundleMode `{Other}` is not `bundled` or `modules`"
			)))
		},
	}
}

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use self::Fn as Normalize_Mode;
