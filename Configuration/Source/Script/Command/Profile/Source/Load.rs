//! # Script::Command::Profile::Source::Load: Load the workspace configuration whose profiles this module reports.

/// Load the workspace configuration whose profiles this module reports.
pub(crate) fn Fn(
	LandRoot: &Path,
) -> ErrorResultType<Configuration::MaintainConfigurationRow> {
	Configuration::Load::Workspace::Fn(&M!(LandRoot |> Lossy)).map_err(
		|Cause| {
			RuntimeErrorEnum::Refused(format!(
				"configuration not loaded: {Cause}"
			))
		},
	)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Configuration;
