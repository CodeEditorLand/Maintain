//! # Run::Setup::CLI::Resolve::Dispatch: Dispatch one run subcommand.

/// Dispatch one run subcommand.
pub(crate) fn Fn(
	Argument: &ContractArgumentRow,

	Command: &Verb,

	Config: &Configuration::MaintainConfigurationRow,
) -> ErrorResultType<()> {
	if let Some(Selection) = Command.Selection() {
		return crate::Configuration::Profile::CLI::Inspect::Dispatch::Fn(
			Selection,
			&Argument.EnvironmentOverride,
			Config,
			Mode::Run,
		);
	}

	match Command {
		Verb::Run { Profile, HotReload, DryRun } => {
			crate::Run::Setup::CLI::Launch::Run::Fn(
				Argument, Profile, Config, *DryRun, *HotReload,
			)
		},

		_ => unreachable!("shared profile commands are dispatched by Inspect::Dispatch"),
	}
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{
	CLI::Run::Contract::{
		Argument::ContractArgumentRow,
		Verb::ContractVerbEnumType as Verb,
	},
	Configuration,
	Configuration::Profile::CLI::Selection::Mode,
};
