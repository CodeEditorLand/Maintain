//! # RunConfig::New: build one configuration from the switches

impl RunConfiguration {

	/// Build one configuration from the switches and a resolved environment.
	pub fn New(
		Argument: &Argument,

		EnvironmentVariables: BBTreeMap<String, String>,
	) -> Self {
		Self {
			Command: Argument.Command.clone(),

			EnvironmentVariables,

			HotReload: Argument.HotReload,

			LiveReloadPort: Argument.LiveReloadPort,

			ProfileName: Argument.Profile.clone(),

			Watch: Argument.Watch,

			Workbench: Argument.Workbench.clone(),

			WorkingDir: Argument.Directory.clone(),
		}
	}
}

use bbtree::unsync::BBTreeMap;

use ::RunArgument::RunArgumentRunArgument as Argument;

use super::RunConfiguration;
