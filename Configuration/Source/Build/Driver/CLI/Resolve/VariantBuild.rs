//! # Build::Driver::CLI::Resolve::VariantBuild: Build one shell variant through the single-name resolution path.

/// Build one shell variant through the single-name resolution path.
pub(crate) fn Fn(Argument:&Struct, Config:&Configuration::Struct) -> Type<()> {
	let LandRoot = ::Runtime::Root::Fn::Fn()?;

	let Shell = match crate::Build::Resolution::Variant::Resolution::Resolve::Fn(
		&LandRoot,
		Some(
			Argument
				.Variant
				.as_deref()
				.or(Argument.Flavor.as_deref())
				.unwrap_or("Mountain"),
		),
		Argument.Flavor.as_deref(),
		Argument.Profile.as_deref(),
	) {
		Ok(Resolution) => Resolution,

		Err(Enum::Refused(Cause)) => {
			return Err(Enum::Refused(Cause));
		},

		Err(Cause) => return Err(Cause),
	};

	let ProfileName = Argument.Profile.clone().unwrap_or_else(|| {
		crate::Build::Resolution::Variant::Resolution::Default_Profile::Fn(
			&Shell.Variant,
		)
	});

	crate::Build::Resolution::Variant::Resolution::Print::Fn(&Shell);

	if Argument.DryRun {
		println!("\nDry run complete. No changes made.");

		return Ok(());
	}

	let mut Effective = Argument.clone();

	Effective.Profile = Some(ProfileName.clone());

	// The resolved variant shell environment is supplied beside the canonical
	// plan (it may extend the composed Cargo/Air features); the plan remains
	// the one resolver and the explicit `--Env` pairs stay validated overrides.
	let Supplied:Vec<(String, String)> = Shell
		.Environment
		.iter()
		.map(|(Key, Value)| (Key.clone(), Value.clone()))
		.collect();

	crate::Build::Driver::CLI::Resolve::Build::With_Supplied_Environment(
		&Effective,
		&ProfileName,
		Config,
		false,
		&Supplied,
	)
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
			Dispatch::Fn as Dispatch,
			Route_Profiles::Fn as Route_Profiles,
			Route_Show::Fn as Route_Show,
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
use self::Fn as VariantBuild;
