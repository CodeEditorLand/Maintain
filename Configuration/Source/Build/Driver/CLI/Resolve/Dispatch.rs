//! # Build::Driver::CLI::Resolve::Dispatch: Dispatch one build subcommand.

/// Dispatch one build subcommand.
pub(crate) fn Fn(
	Argument: &BuildArgumentRow,

	Command: &Verb,

	Config: &Configuration::MaintainConfigurationRow,
) -> ErrorResultType<()> {
	if let Some(Selection) = Command.Selection() {
		return crate::Configuration::Profile::CLI::Inspect::Dispatch::Fn(
			Selection,
			&Argument.EnvironmentOverride,
			Config,
			Mode::Build,
		);
	}

	match Command {
		Verb::Build { Profile, DryRun } => {
			Build(Argument, Profile, Config, *DryRun)
		},

		Verb::Plan { Profile } => {
			let LandRoot = ::Runtime::Root::Fn::Fn()?;

			let Plan = crate::Build::Resolution::Plan::With_Configuration::Fn(
				&LandRoot,
				Profile,
				&Argument.EnvironmentOverride,
				Config,
			)?;

			let Text = crate::Build::Resolution::Plan::JSON::Fn(&Plan)
				.map_err(RuntimeErrorEnum::Manifest)?;

			println!("{Text}");

			Ok(())
		},

		Verb::Package { Command } => {
			crate::Build::Package::CLI::Run(Command, Config)
		},

		_ => unreachable!("shared profile commands are dispatched by Inspect::Dispatch"),
	}
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::{
	Build::Driver::CLI::Resolve::Build::Fn as Build,
	CLI::Build::{Argument::BuildArgumentRow, Verb::BuildVerbEnum as Verb},
	Configuration,
	Configuration::Profile::CLI::Selection::Mode,
};
