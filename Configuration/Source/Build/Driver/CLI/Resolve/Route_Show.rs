//! # Build::Driver::CLI::Resolve::Route_Show: Show a route profile the configuration does not declare: its preset row and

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

use self::Fn as Route_Show;
use crate::Build::Driver::CLI::Resolve::VariantBuild::Fn as VariantBuild;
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

/// Show a route profile the configuration does not declare: its preset row and
/// the env pairs the build receives.
pub(crate) fn Fn(Name:&str, Cause:&Enum) -> Type<()> {
	let LandRoot = crate::Runtime::Root::Fn::Fn()?;

	let Some(Row) = crate::Build::Resolution::Route::Profile::For_Profile::Fn(&LandRoot, Name)? else {
		return Err(Enum::Refused(Cause.to_string()));
	};

	println!("\nProfile:: {}", Name.green());

	println!("{}\n", "=".repeat(50));

	println!(
		"Description: Route profile for preset {} (single Route record)",
		Row.Preset
	);

	println!("\nRoute:");

	println!("  {}", crate::Build::Resolution::Route::Output::Summary::Fn(&Row));

	println!("\nEnvironment:");

	for (Key, Value) in crate::Build::Resolution::Route::Output::Env_Pairs::Fn(&Row) {
		println!("  {Key} = {Value}");
	}

	Ok(())
}
