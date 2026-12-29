//! # Build::Driver::CLI::Resolve::Dispatch: Dispatch one build subcommand.

/// Dispatch one build subcommand.
pub(crate) fn Fn(
	Argument:&Struct,

	Command:&Verb,

	Config:&Configuration::Struct,
) -> Type<()> {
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
				.map_err(Enum::Manifest)?;

			println!("{Text}");

			Ok(())
		},

		Verb::Package { Command } => {
			crate::Build::Package::CLI::Run(Command, Config)
		},
	}
}

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Build::Driver::CLI::{
		Compile::{
			Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources,
			Compile_Cocoon::Fn as Compile_Cocoon,
			Compile_Wind::Fn as Compile_Wind,
			Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest,
			Wind_IPC_Digest::Fn as Wind_IPC_Digest,
		},
		Environment::{
			Featureless_Defaults::Fn as Featureless_Defaults,
			Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend,
			Publish_Environment::Fn as Publish_Environment,
			Relevant::Fn as Relevant,
			Web::Fn as Web,
		},
		Producer::Rest_Producer::Struct as Rest_Producer,
		Resolve::{
			Build::Fn as Build,
			Route_Profiles::Fn as Route_Profiles,
			Route_Show::{Fn as Route_Show, Resolve as Route_Resolve},
			VariantBuild::Fn as VariantBuild,
		},
		Size::{Dir_Bytes::Fn as Dir_Bytes, Size::Fn as Size},
		Stage::{
			Execute::Fn as Execute,
			Prepare::Fn as Prepare,
			Server::Fn as Server,
			Stage_Sidecar::Fn as Stage_Sidecar,
			TauriConfigOverride::Fn as TauriConfigOverride,
		},
	},
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
};
use ::Runtime::Command::Stream;
use self::Fn as Dispatch;
