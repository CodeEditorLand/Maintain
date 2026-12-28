//! # Run::Setup::Config::New: build one configuration from the switches

impl Struct {

	/// Build one configuration from the switches and a resolved environment.
	pub fn New(
		Argument:&Argument,

		EnvironmentVariables:HashMap<String, String>,
	) -> Self {
		Self {
			Command:Argument.Command.clone(),

			EnvironmentVariables,

			HotReload:Argument.HotReload,

			LiveReloadPort:Argument.LiveReloadPort,

			ProfileName:Argument.Profile.clone(),

			Watch:Argument.Watch,

			Workbench:Argument.Workbench.clone(),

			WorkingDir:Argument.Directory.clone(),
		}
	}
}

use std::collections::HashMap;

use super::Struct;

use crate::Run::Setup::Argument::Struct as Argument;
