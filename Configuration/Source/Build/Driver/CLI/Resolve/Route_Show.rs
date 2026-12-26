//! # Build::Driver::CLI::Resolve::Route_Show: Show a route profile the configuration does not declare: its preset row and

/// Show a route profile the configuration does not declare: its preset row and
/// the env pairs the build receives.
pub(crate) fn Fn(Name:&str, Cause:&Enum) -> Type<()> {

	let LandRoot = crate::Runtime::Root::Fn::Fn()?;

	let Some(Row) = crate::Build::Resolution::Route::Profile::For_Profile::Fn(
		&LandRoot, Name,
	)?
	else {
		return Err(Enum::Refused(Cause.to_string()));
	};

	println!("\nProfile:: {}", Name.green());

	println!("{}\n", "=".repeat(50));

	println!(
		"Description: Route profile for preset {} (single Route record)",

		Row.Preset
	);

	println!("\nRoute:");

	println!(
		"  {}",

		crate::Build::Resolution::Route::Output::Summary::Fn(&Row)
	);

	println!("\nEnvironment:");

	for (Key, Value) in
		crate::Build::Resolution::Route::Output::Env_Pairs::Fn(&Row)

	{
		println!("  {Key} = {Value}");
	}

	Ok(())
}

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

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
	Runtime::{
		Command::Stream,
		Error::{Enum, Result::Type},
	},
};

use self::Fn as Route_Show;
