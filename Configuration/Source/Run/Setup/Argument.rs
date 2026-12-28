//! # Run::Setup::Argument: the environment-driven run switches
//!
//! ## Contract
//!
//! - `Struct`: every switch the standalone `Run::Entry::Execute` entry accepts
//!   - working directory, profile, hot-reload, watch, live-reload port,
//!   workbench, debug, level, Node.js environment and version, dependency
//!   source, `KEY=VALUE` environment overrides, verbose, dry-run and the
//!   command.
//! - `MUST` keep every `env` name as its shipped literal (mechanism: the `env =
//!   ...` attributes and the `Run::Values::Fallback` constants).
//! - `MUST` keep every long flag name in PascalCase (mechanism: the explicit
//!   `long = "..."` attribute on every field).
//! - `MUST` parse the switches only through the derived `parse()` (mechanism:
//!   `clap::Parser` derive).
//!
//! ## Limits
//!
//! - Does not resolve a switch into a run configuration; `Run::Setup::Config`
//!   does.
//! - Does not own a shared default; `Directory` and `Profile` read theirs from
//!   `Run::Values::Fallback`, the rest are inline.
//!
//! Implementation detail: `DirEnvironmentVariable`,
//! `ProfileEnvironmentVariable`, `LiveReloadPortEnvironmentVariable`,
//! `WorkbenchEnvironmentVariable`, `LevelEnvironmentVariable`,
//! `NodeEnvironmentVariable`, `NodeVersionEnvironmentVariable` and
//! `DependencyEnvironmentVariable` are the variable names this struct's own
//! attributes read, and no other definition reads them.

pub mod Variable;

#[derive(Parser, Debug, Clone)]
pub struct Struct {

	/// The working directory the development server starts in.
	#[arg(long = "Directory", env = crate::Run::Setup::Argument::Variable::DirEnvironmentVariable::Const, default_value = DirectoryDefault, alias = "directory")]
	pub Directory:PathBuf,

	/// The build profile the run resolves.
	#[arg(long = "Profile", short = 'p', env = crate::Run::Setup::Argument::Variable::ProfileEnvironmentVariable::Const,
		default_value = ProfileDefault,
		alias = "profile"
	)]
	pub Profile:String,

	/// Rebuild and restart the development server on a change.
	#[arg(long = "HotReload", env = HotReloadEnvironmentVariable, default_value = "true", aliases = ["hotreload", "hot-reload"])]
	pub HotReload:bool,

	/// Watch the tree while the development server runs.
	#[arg(long = "Watch", env = WatchEnvironmentVariable, default_value = "true", alias = "watch")]
	pub Watch:bool,

	/// The port the live-reload client connects to.
	#[arg(long = "LiveReloadPort", env = crate::Run::Setup::Argument::Variable::LiveReloadPortEnvironmentVariable::Const,
		default_value = "3001",
		aliases = ["livereloadport", "live-reload-port"]
	)]
	pub LiveReloadPort:u16,

	/// Override the workbench type.
	#[arg(long = "Workbench", short = 'w', env = crate::Run::Setup::Argument::Variable::WorkbenchEnvironmentVariable::Const, alias = "workbench")]
	pub Workbench:Option<String>,

	/// Run in debug mode with the additional logging it implies.
	#[arg(long = "Debug", env = DebugEnvironmentVariable, alias = "debug")]
	pub Debug:Option<String>,

	/// The log level of the run.
	#[arg(long = "Level", short = 'l', env = crate::Run::Setup::Argument::Variable::LevelEnvironmentVariable::Const, alias = "level")]
	pub Level:Option<String>,

	/// The Node.js environment, development or production.
	#[arg(long = "NodeEnvironment", env = crate::Run::Setup::Argument::Variable::NodeEnvironmentVariable::Const, aliases = ["nodeenvironment", "node-environment"])]
	pub NodeEnvironment:Option<String>,

	/// The Node.js version to use.
	#[arg(long = "NodeVersion", env = crate::Run::Setup::Argument::Variable::NodeVersionEnvironmentVariable::Const, aliases = ["nodeversion", "node-version"])]
	pub NodeVersion:Option<String>,

	/// The dependency source.
	#[arg(long = "Dependency", env = crate::Run::Setup::Argument::Variable::DependencyEnvironmentVariable::Const, alias = "dependency")]
	pub Dependency:Option<String>,

	/// Override environment variables as `KEY=VALUE`; repeatable.
	#[arg(
		long = "Env",
		value_parser = KeyValue::Fn::<String, String>,
		action = clap::ArgAction::Append,
		alias = "env"
	)]
	pub Environment:Vec<(String, String)>,

	/// Print every resolved value.
	#[arg(long = "Verbose", short = 'v', alias = "verbose")]
	pub Verbose:bool,

	/// Print the resolved configuration and run nothing.
	#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
	pub DryRun:bool,

	/// The run command and its arguments.
	#[arg(last = true)]
	pub Command:Vec<String>,
}

use std::path::PathBuf;

use clap::Parser;

use crate::{
	Configuration::Parse::KeyValue,
	Run::Values::Fallback::{
		Const as DirectoryDefault,
		Switch::{
			DebugEnvironmentVariable::Const as DebugEnvironmentVariable,
			HotReloadEnvironmentVariable::Const as HotReloadEnvironmentVariable,
			ProfileDefault::Const as ProfileDefault,
			WatchEnvironmentVariable::Const as WatchEnvironmentVariable,
		},
	},
};
