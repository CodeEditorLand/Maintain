//! # CLI::Run::Contract::Argument: the run command's argument set
//!
//! ## Contract
//!
//! - `ContractArgumentRow`: the clap argument set for one configuration-driven
//!   run: the optional `Verb::Enum` subcommand, the profile shortcut, the
//!   shared global overrides and the run-only `HotReload`, `Watch` and
//!   `LiveReloadPort` switches. The three switches are written to the child
//!   environment as `HOT_RELOAD`, `WATCH` and `LIVE_RELOAD_PORT`.
//! - `MUST` every long flag be PascalCase and shared flags keep the same
//!   spelling as the build parser.
//! - Refuses a malformed profile name or `KEY=VALUE` override when clap parses
//!   them (mechanism: `value_parser = Profile::Fn` / `KeyValue::Fn`).
//!
//! ## Limits
//!
//! - Does not validate profiles beyond the parser, and does not dispatch the
//!   run; `CLI::Run::Contract::Dispatch::Fn` owns dispatch.
//! - Does not define the subcommands; `CLI::Run::Contract::Verb::Enum` owns
//!   them.
//!
//! Because: the run parser is one struct, so `--HotReload` and
//! `--LiveReloadPort` exist once and the dispatcher cannot be handed a
//! second, divergent set.

/// The argument set of one configuration-driven development run.
#[derive(Parser, Debug, Clone)]
#[command(
	name = "Run",
	author,
	version,
	about = "Land run system: configuration-driven development runs",
	long_about = concat!(
		"A configuration-driven run system that triggers development ",
		"runs through Cargo instead of shell scripts. Reads the ",
		"configuration from .vscode/land-config.json and supports ",
		"multiple run profiles with hot reload."
	)
)]
pub struct ContractArgumentRow {
	/// The run subcommand, or the profile shortcut when it is omitted.
	#[command(subcommand)]
	pub Command: Option<Verb::ContractVerbEnumType>,

	/// The run profile to use.
	#[arg(long = "Profile", short = 'p', value_parser = Profile::Fn, alias = "profile")]
	pub Profile: Option<String>,

	/// The configuration file the run reads.
	#[arg(long = "Config", short = 'c', global = true, alias = "config")]
	pub Config: Option<std::path::PathBuf>,

	/// Override the workbench type.
	#[arg(long = "Workbench", short = 'w', global = true, alias = "workbench")]
	pub Workbench: Option<String>,

	/// Override the Node.js version.
	#[arg(long = "NodeVersion", short = 'n', global = true, aliases = ["nodeversion", "node-version"])]
	pub NodeVersion: Option<String>,

	/// Override the Node.js environment.
	#[arg(
		long = "Environment",
		short = 'e',
		global = true,
		alias = "environment"
	)]
	pub Environment: Option<String>,

	/// Override the dependency source.
	#[arg(
		long = "Dependency",
		short = 'd',
		global = true,
		alias = "dependency"
	)]
	pub Dependency: Option<String>,

	/// Override environment variables as `KEY=VALUE`; repeatable.
	#[arg(
		long = "Env",
		value_parser = KeyValue::Fn::<String, String>,
		global = true,
		action = clap::ArgAction::Append,
		alias = "env"
	)]
	pub EnvironmentOverride: Vec<(String, String)>,

	/// Rebuild and restart the development server on a change.
	#[arg(long = "HotReload", default_value = "true", global = true, aliases = ["hotreload", "hot-reload"])]
	pub HotReload: bool,

	/// Watch the tree while the development server runs.
	#[arg(
		long = "Watch",
		default_value = "true",
		global = true,
		alias = "watch"
	)]
	pub Watch: bool,

	/// The port the live-reload client connects to.
	#[arg(long = "LiveReloadPort", default_value = "3001", global = true, aliases = ["livereloadport", "live-reload-port"])]
	pub LiveReloadPort: u16,

	/// Print the resolved configuration and run nothing.
	#[arg(long = "DryRun", global = true, aliases = ["dryrun", "dry-run"])]
	pub DryRun: bool,

	/// Print every resolved value.
	#[arg(long = "Verbose", short = 'v', global = true, alias = "verbose")]
	pub Verbose: bool,

	/// Merge the shell environment with the profile environment.
	#[arg(long = "MergeEnv", default_value = "true", global = true, aliases = ["mergeenv", "merge-env"])]
	pub MergeEnvironment: bool,

	/// Arguments passed through to the run command.
	#[arg(last = true)]
	pub RunArgs: Vec<String>,
}

use clap::Parser;
use ::ConfigurationCore::Parse::{KeyValue, Profile};

use crate::CLI::Run::Contract::Verb;
