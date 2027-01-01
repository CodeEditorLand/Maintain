//! # Script::Release::Sign::Verify::Assess: The `spctl --assess` step a configured `gatekeeper_assess: true` asks for.

/// The `spctl --assess` step a configured `gatekeeper_assess: true` asks for.
pub(crate) fn Fn(
	LandRoot: &Path,

	App: &Path,

	DryRun: bool,
) -> ErrorResultType<()> {
	crate::Script::Release::Sign::Support::Command::Run::Fn(
		LandRoot,
		"spctl",
		&[
			"--assess".to_string(),
			"--type".to_string(),
			"execute".to_string(),
			"--verbose".to_string(),
			App.display().to_string(),
		],
		DryRun,
	)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Command;
