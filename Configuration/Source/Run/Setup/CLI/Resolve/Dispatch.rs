//! # Run::Setup::CLI::Resolve::Dispatch: Dispatch one run subcommand.

/// Dispatch one run subcommand.
pub(crate) fn Fn(
	Argument:&Struct,

	Command:&Verb,

	Config:&Configuration::Struct,
) -> Type<()> {

	match Command {
		Verb::Run { Profile, HotReload: _HotReload, DryRun } => {
			crate::Run::Setup::CLI::Launch::Run::Fn(
				Argument, Profile, Config, *DryRun,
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
			crate::Configuration::Profile::CLI::Inspect::Show::Fn(
				Profile, Config, " ", false, false,
			)
		},

		Verb::ValidateProfile { Profile } => {
			crate::Configuration::Profile::CLI::Inspect::Validate::Fn(
				Profile, Config, " ", false,
			)
		},

		Verb::Resolve { Profile, Format: _Format } => {
			crate::Configuration::Profile::CLI::Inspect::Resolve::Fn(
				Profile, Config, " ", false,
			)
		},
	}
}

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

use crate::{
	CLI::Run::Contract::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::{
		Command::Stream,
		Error::{Enum, Result::Type},
	},
};
