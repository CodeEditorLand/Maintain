//! # RunArgument: the environment-driven run switches
//!
//! ## Contract
//!
//! - `RunArgumentRunArgument`: every switch the standalone
//!   `Run::Entry::Execute` entry accepts
//!   - working directory, profile, hot-reload, watch, live-reload port,
//!   workbench, debug, level, Node.js environment and version, dependency
//!   source, `KEY=VALUE` environment overrides, verbose, dry-run and the
//!   command.
//! - `MUST` keep every `env` name as its shipped literal (mechanism: the `env =
//!   ...` attributes and the `RunFallback` constants).
//! - `MUST` keep every long flag name in PascalCase (mechanism: the explicit
//!   `long = "..."` attribute on every field).
//! - `MUST` parse the switches only through the derived `parse()` (mechanism:
//!   `clap::Parser` derive).
//!
//! ## Limits
//!
//! - Does not resolve a switch into a run configuration; `RunConfig` does.
//! - Does not own a shared default; `Directory` and `Profile` read theirs from
//!   `RunFallback`, the rest are inline.
//!
//! Implementation detail: `DirEnvironmentVariable`,
//! `ProfileEnvironmentVariable`, `LiveReloadPortEnvironmentVariable`,
//! `WorkbenchEnvironmentVariable`, `LevelEnvironmentVariable`,
//! `NodeEnvironmentVariable`, `NodeVersionEnvironmentVariable` and
//! `DependencyEnvironmentVariable` are the variable names this struct's own
//! attributes read, and no other definition reads them.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]
#[derive(Parser, Debug, Clone)]
pub struct RunArgumentRunArgument {
	/// The working directory the development server starts in.
	#[arg(long = "Directory", env = ::RunVariable::DirEnvironmentVariable::Const, default_value = DirectoryDefault, alias = "directory")]
	pub Directory: PathBuf,

	/// The build profile the run resolves.
	#[arg(long = "Profile", short = 'p', env = ::RunVariable::ProfileEnvironmentVariable::Const,
		default_value = ProfileDefault,
		alias = "profile"
	)]
	pub Profile: String,

	/// Rebuild and restart the development server on a change.
	#[arg(long = "HotReload", env = HotReloadEnvironmentVariable, default_value = "true", aliases = ["hotreload", "hot-reload"])]
	pub HotReload: bool,

	/// Watch the tree while the development server runs.
	#[arg(long = "Watch", env = WatchEnvironmentVariable, default_value = "true", alias = "watch")]
	pub Watch: bool,

	/// The port the live-reload client connects to.
	#[arg(long = "LiveReloadPort", env = ::RunVariable::LiveReloadPortEnvironmentVariable::Const,
		default_value = "3001",
		aliases = ["livereloadport", "live-reload-port"]
	)]
	pub LiveReloadPort: u16,

	/// Override the workbench type.
	#[arg(long = "Workbench", short = 'w', env = ::RunVariable::WorkbenchEnvironmentVariable::Const, alias = "workbench")]
	pub Workbench: Option<String>,

	/// Run in debug mode with the additional logging it implies.
	#[arg(long = "Debug", env = DebugEnvironmentVariable, alias = "debug")]
	pub Debug: Option<String>,

	/// The log level of the run.
	#[arg(long = "Level", short = 'l', env = ::RunVariable::LevelEnvironmentVariable::Const, alias = "level")]
	pub Level: Option<String>,

	/// The Node.js environment, development or production.
	#[arg(long = "NodeEnvironment", env = ::RunVariable::NodeEnvironmentVariable::Const, aliases = ["nodeenvironment", "node-environment"])]
	pub NodeEnvironment: Option<String>,

	/// The Node.js version to use.
	#[arg(long = "NodeVersion", env = ::RunVariable::NodeVersionEnvironmentVariable::Const, aliases = ["nodeversion", "node-version"])]
	pub NodeVersion: Option<String>,

	/// The dependency source.
	#[arg(long = "Dependency", env = ::RunVariable::DependencyEnvironmentVariable::Const, alias = "dependency")]
	pub Dependency: Option<String>,

	/// Override environment variables as `KEY=VALUE`; repeatable.
	#[arg(
		long = "Env",
		value_parser = KeyValue::Fn::<String, String>,
		action = clap::ArgAction::Append,
		alias = "env"
	)]
	pub Environment: Vec<(String, String)>,

	/// Print every resolved value.
	#[arg(long = "Verbose", short = 'v', alias = "verbose")]
	pub Verbose: bool,

	/// Print the resolved configuration and run nothing.
	#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
	pub DryRun: bool,

	/// The run command and its arguments.
	#[arg(last = true)]
	pub Command: Vec<String>,
}

use std::path::PathBuf;

use clap::Parser;
use ::ConfigurationCore::Parse::KeyValue;
use ::RunFallback::{
	Const as DirectoryDefault,
	Switch::{
		DebugEnvironmentVariable::Const as DebugEnvironmentVariable,
		HotReloadEnvironmentVariable::Const as HotReloadEnvironmentVariable,
		ProfileDefault::Const as ProfileDefault,
		WatchEnvironmentVariable::Const as WatchEnvironmentVariable,
	},
};
