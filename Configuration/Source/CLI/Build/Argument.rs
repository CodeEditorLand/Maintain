//! # CLI::Build::Argument: the build command's argument set
//!
//! ## Contract
//!
//! - `Struct`: clap parser for a configuration-driven build: subcommand,
//!   profile, configuration path, global overrides (`Workbench`, `NodeVersion`,
//!   `Environment`, `Dependency`, repeatable `Env`), `DryRun`, `Verbose`,
//!   `MergeEnvironment` and passthrough `BuildArgs`.

/// The argument set of one configuration-driven build.
#[derive(Parser, Debug, Clone)]
#[command(
	name = "Build",
	author,
	version,
	about = "Land build system: configuration-driven builds",
	long_about = concat!(
		"A configuration-driven build system that triggers builds ",
		"through Cargo instead of shell scripts. Reads the ",
		"configuration from .vscode/land-config.json and supports ",
		"multiple build profiles."
	)
)]
pub struct Struct {
	/// The build subcommand, or the profile shortcut when it is omitted.
	#[command(subcommand)]
	pub Command:Option<Enum>,

	/// The build profile to use.
	#[arg(long = "Profile", short = 'p', value_parser = Profile::Fn, alias = "profile")]
	pub Profile:Option<String>,

	/// The configuration file the build reads.
	#[arg(long = "Config", short = 'c', global = true, alias = "config")]
	pub Config:Option<std::path::PathBuf>,

	/// Build one shell variant by name, resolving its workbench entry and
	/// tier set at build time.
	#[arg(long = "Variant", global = true, alias = "variant")]
	pub Variant:Option<String>,

	/// Select flavor overlays (`RustOnly`, `NodeFirst`, `Full`, `Bundled`,
	/// `Reactor`), joined by `+`; mutually exclusive overlays are rejected.
	#[arg(long = "Flavor", global = true, alias = "flavor")]
	pub Flavor:Option<String>,

	/// Override the workbench type.
	#[arg(long = "Workbench", short = 'w', global = true, alias = "workbench")]
	pub Workbench:Option<String>,

	/// Override the Node.js version.
	#[arg(long = "NodeVersion", short = 'n', global = true, aliases = ["nodeversion", "node-version"])]
	pub NodeVersion:Option<String>,

	/// Override the Node.js environment.
	#[arg(
		long = "Environment",
		short = 'e',
		global = true,
		alias = "environment"
	)]
	pub Environment:Option<String>,

	/// Override the dependency source.
	#[arg(
		long = "Dependency",
		short = 'd',
		global = true,
		alias = "dependency"
	)]
	pub Dependency:Option<String>,

	/// Override environment variables as `KEY=VALUE`; repeatable.
	#[arg(
		long = "Env",
		value_parser = KeyValue::Fn::<String, String>,
		global = true,
		action = clap::ArgAction::Append,
		alias = "env"
	)]
	pub EnvironmentOverride:Vec<(String, String)>,

	/// Print the resolved configuration and build nothing.
	#[arg(long = "DryRun", global = true, aliases = ["dryrun", "dry-run"])]
	pub DryRun:bool,

	/// Print every resolved value.
	#[arg(long = "Verbose", short = 'v', global = true, alias = "verbose")]
	pub Verbose:bool,

	/// Merge the shell environment with the profile environment.
	#[arg(long = "MergeEnv", default_value = "true", global = true, aliases = ["mergeenv", "merge-env"])]
	pub MergeEnvironment:bool,

	/// Arguments passed through to the build command.
	#[arg(last = true)]
	pub BuildArgs:Vec<String>,
}

use clap::Parser;

use crate::Configuration::Parse::{KeyValue, Profile};
use super::Verb::Enum;
