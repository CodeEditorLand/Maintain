//! # Build::Driver::CLI::Resolve::Route_Profiles: List the route profiles the single Route record declares and the

/// List the route profiles the single Route record declares and the
/// configuration does not name (`debug-server`, `production-server`, ...).
pub(crate) fn Fn(Config:&Configuration::Struct) -> Type<()> {
	let LandRoot = ::Runtime::Root::Fn::Fn()?;

	let Rows =
		crate::Build::Resolution::Route::Profile::All_Profiles::Fn(&LandRoot)?;

	let Extra:Vec<_> = Rows
		.iter()
		.filter(|Each| !Config.Profiles.contains_key(&Each.Profile))
		.collect();

	let Generated:Vec<_> = crate::Build::Resolution::Profile_Descriptor::All()
		.iter()
		.filter(|Each| {
			Each.Reactor
				&& !Config.Profiles.contains_key(Each.Name)
				&& !Rows.iter().any(|Row| Row.Profile.as_str() == Each.Name)
		})
		.collect();

	if Extra.is_empty() && Generated.is_empty() {
		return Ok(());
	}

	if !Extra.is_empty() {
		println!(
			"\nRoute Profiles (single Route record, not in .vscode/land-config.json):"
		);

		println!();

		for Row in Extra {
			println!(
				"  {:<24} - preset {} (route {}, variant {})",
				Row.Profile, Row.Preset, Row.LandRoute, Row.Variant
			);
		}
	}

	if !Generated.is_empty() {
		println!(
			"\nGenerated Reactor Variations (not in .vscode/land-config.json):"
		);

		println!();

		for Each in Generated {
			println!(
				"  {:<32} - base {} (preset {}, icon {})",
				Each.Name, Each.Base, Each.Preset, Each.Icon
			);
		}
	}

	Ok(())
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
			Route_Show::Fn as Route_Show,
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
use self::Fn as Route_Profiles;
