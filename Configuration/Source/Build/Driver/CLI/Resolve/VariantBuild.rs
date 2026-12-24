//! # Build::Driver::CLI::Resolve::VariantBuild: Build one shell variant through the single-name resolution path.

/// Build one shell variant through the single-name resolution path.
pub(crate) fn Fn(Argument:&Struct, Config:&Configuration::Struct) -> Type<()> {
	let LandRoot = crate::Runtime::Root::Fn::Fn()?;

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
		crate::Build::Resolution::Variant::Resolution::Default_Profile::Fn(&Shell.Variant)
	});

	crate::Build::Resolution::Variant::Resolution::Print::Fn(&Shell);

	if Argument.DryRun {
		println!("\nDry run complete. No changes made.");

		return Ok(());
	}

	let mut Effective = Argument.clone();

	Effective.Profile = Some(ProfileName.clone());

	for (Key, Value) in &Shell.Environment {
		Effective.EnvironmentOverride.push((Key.clone(), Value.clone()));
	}

	Build(&Effective, &ProfileName, Config, false)
}

use std::{collections::HashMap, path::PathBuf};
use colored::Colorize;
use crate::{
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::{
		Command::Stream,
		Error::{Enum, Result::Type},
	},
};

use self::Fn as VariantBuild;
use crate::Build::Driver::CLI::Resolve::Dispatch::Fn as Dispatch;
use crate::Build::Driver::CLI::Resolve::Build::Fn as Build;
use crate::Build::Driver::CLI::Size::Size::Fn as Size;
use crate::Build::Driver::CLI::Size::Dir_Bytes::Fn as Dir_Bytes;
use crate::Build::Driver::CLI::Environment::Relevant::Fn as Relevant;
use crate::Build::Driver::CLI::Environment::Featureless_Defaults::Fn as Featureless_Defaults;
use crate::Build::Driver::CLI::Environment::Publish_Environment::Fn as Publish_Environment;
use crate::Build::Driver::CLI::Environment::Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend;
use crate::Build::Driver::CLI::Environment::Web::Fn as Web;
use crate::Build::Driver::CLI::Stage::Server::Fn as Server;
use crate::Build::Driver::CLI::Stage::Prepare::Fn as Prepare;
use crate::Build::Driver::CLI::Compile::Compile_Cocoon::Fn as Compile_Cocoon;
use crate::Build::Driver::CLI::Compile::Compile_Wind::Fn as Compile_Wind;
use crate::Build::Driver::CLI::Compile::Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest;
use crate::Build::Driver::CLI::Compile::Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources;
use crate::Build::Driver::CLI::Compile::Wind_IPC_Digest::Fn as Wind_IPC_Digest;
use crate::Build::Driver::CLI::Producer::Rest_Producer::Struct as Rest_Producer;
use crate::Build::Driver::CLI::Stage::Execute::Fn as Execute;
use crate::Build::Driver::CLI::Stage::Stage_Sidecar::Fn as Stage_Sidecar;
use crate::Build::Driver::CLI::Stage::TauriConfigOverride::Fn as TauriConfigOverride;
use crate::Build::Driver::CLI::Resolve::Route_Profiles::Fn as Route_Profiles;
use crate::Build::Driver::CLI::Resolve::Route_Show::Fn as Route_Show;
