//! # Run::Setup::CLI::Resolve::Dispatch: Dispatch one run subcommand.

/// Dispatch one run subcommand.
pub(crate) fn Fn(
	Argument:&ContractArgumentRow,

	Command:&Verb,

	Config:&Configuration::MaintainConfigurationRow,
) -> ErrorResultType<()> {

	match Command {
		Verb::Run { Profile, HotReload, DryRun } => {
			crate::Run::Setup::CLI::Launch::Run::Fn(
				Argument, Profile, Config, *DryRun, *HotReload,
			)
		},

		Verb::ListProfiles { Verbose } => {
			crate::Configuration::Profile::CLI::Present::List::Fn(
				"Land Run System - Available Profiles",

				Config,

				*Verbose,
				" ",

				" ",

				false,
			)
		},

		Verb::ShowProfile { Profile } => {
			let LandRoot = ::Runtime::Root::Fn::Fn()?;

			let Context = crate::Build::Resolution::Plan::Resolve(
				&LandRoot,

				Profile,

				&Argument.EnvironmentOverride,

				&[],

				Config,
			)?;

			crate::Configuration::Profile::CLI::Inspect::Show::From_Plan(
				&Context, Config, " ", false, false,
			)
		},

		Verb::ValidateProfile { Profile } => {
			let LandRoot = ::Runtime::Root::Fn::Fn()?;

			let Context = crate::Build::Resolution::Plan::Resolve(
				&LandRoot,

				Profile,

				&Argument.EnvironmentOverride,

				&[],

				Config,
			)?;

			crate::Configuration::Profile::CLI::Inspect::Validate::From_Plan(
				&Context, Config, " ", false,
			)
		},

		Verb::Resolve { Profile, Format } => {
			let LandRoot = ::Runtime::Root::Fn::Fn()?;

			let Context = crate::Build::Resolution::Plan::Resolve(
				&LandRoot,

				Profile,

				&Argument.EnvironmentOverride,

				&[],

				Config,
			)?;

			crate::Configuration::Profile::CLI::Inspect::Resolve::With_Format_From_Plan(
				&Context, " ", false, Format,
			)
		},
	}
}

use colored::Colorize;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{
	CLI::Run::Contract::{
		Argument::ContractArgumentRow,
		Verb::ContractVerbEnumType as Verb,
	},
	Configuration,
	Configuration::Profile::ConfigurationProfileRow as Profile,
};
