//! # Build::Driver::CLI::Resolve::Dispatch: Dispatch one build subcommand.

/// Dispatch one build subcommand.
pub(crate) fn Fn(
	Argument:&BuildArgumentRow,

	Command:&Verb,

	Config:&Configuration::MaintainConfigurationRow,
) -> ErrorResultType<()> {

	match Command {
		Verb::Build { Profile, DryRun } => {
			Build(Argument, Profile, Config, *DryRun)
		},

		Verb::ListProfiles { Verbose } => {
			crate::Configuration::Profile::CLI::Present::List::Fn(
				"Land Build System - Available Profiles",

				Config,

				*Verbose,
				"  ",

				"    ",

				true,
			)?;

			Route_Profiles(Config)
		},

		Verb::ShowProfile { Profile } => {
			Route_Show(Profile, Config, &Argument.EnvironmentOverride)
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
				&Context, Config, "  ", true,
			)
		},

		Verb::Resolve { Profile, Format } => {
			Route_Resolve(
				Profile,

				Config,

				&Argument.EnvironmentOverride,

				Format,
			)
		},

		Verb::Plan { Profile } => {
			let LandRoot = ::Runtime::Root::Fn::Fn()?;

			let Plan = crate::Build::Resolution::Plan::With_Configuration(
				&LandRoot,

				Profile,

				&Argument.EnvironmentOverride,

				Config,
			)?;

			let Text = crate::Build::Resolution::Plan::JSON(&Plan)
				.map_err(RuntimeErrorEnum::Manifest)?;

			println!("{Text}");

			Ok(())
		},

		Verb::Package { Command } => {
			crate::Build::Package::CLI::Run(Command, Config)
		},
	}
}

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use crate::{
	Build::Driver::CLI::{
		Resolve::{
			Build::Fn as Build,
			Route_Profiles::Fn as Route_Profiles,
			Route_Show::{
				Fn as Route_Show,
				Resolve as Route_Resolve,
			},
		},
	},
	CLI::Build::{
		Argument::BuildArgumentRow,
		Verb::BuildVerbEnum as Verb,
	},
	Configuration,
	Configuration::Profile::ConfigurationProfileRow as Profile,
};

use self::Fn as Dispatch;
