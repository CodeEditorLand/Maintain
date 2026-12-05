
//! # Run::Argument: the environment-driven run switches
//!
//! ## What this is
//!
//! Every switch the standalone `Run::Execute` entry accepts: the working
//! directory, the profile, the hot-reload and watch switches, the
//! live-reload port, the workbench and Node.js overrides, the `KEY=VALUE`
//! environment overrides, and the command itself.
//!
//! ## Why it exists
//!
//! The wrapper scripts describe a run entirely through variables, so each
//! switch is both a flag and a variable. One struct means the flag and the
//! variable cannot disagree about a name, and `Struct::parse()` is the only
//! reader of either.
//!
//! ## What it refuses
//!
//! - A renamed variable: every `env` name is the shipped literal.
//! - A derived flag name: each long name is written out in PascalCase.
//! - A default outside `Fallback`: a value with a second consumer lives
//!   there.
//!
//! Implementation detail: `DirEnv`, `ProfileEnv`, `LiveReloadPortEnv`,
//! `WorkbenchEnv`, `LevelEnv`, `NodeEnv`, `NodeVersionEnv` and
//! `DependencyEnv` are the variable names this struct's own attributes read,
//! and no other definition reads them.

use std::path::PathBuf;

use clap::Parser;

use crate::Configuration::Parse::KeyValue;
use crate::Run::Fallback::Const as DirectoryDefault;
use crate::Run::Fallback::DebugEnv::Const as DebugEnv;
use crate::Run::Fallback::HotReloadEnv::Const as HotReloadEnv;
use crate::Run::Fallback::ProfileDefault::Const as ProfileDefault;
use crate::Run::Fallback::WatchEnv::Const as WatchEnv;

/// The variable naming the working directory.
const DirEnv:&str = "RUN_DIR";

/// The variable naming the profile.
const ProfileEnv:&str = "RUN_PROFILE";

/// The variable naming the live-reload port.
const LiveReloadPortEnv:&str = "LIVE_RELOAD_PORT";

/// The variable overriding the workbench.
const WorkbenchEnv:&str = "Workbench";

/// The variable setting the log level.
const LevelEnv:&str = "Level";

/// The variable naming the Node.js environment.
const NodeEnv:&str = "NODE_ENV";

/// The variable naming the Node.js version.
const NodeVersionEnv:&str = "NODE_VERSION";

/// The variable naming the dependency source.
const DependencyEnv:&str = "Dependency";

/// The environment-driven switch set of one standalone run.
#[derive(Parser, Debug, Clone)]
#[command(
	author,
	version,
	about = "Development run orchestrator with hot-reload support."
)]
pub struct Struct {
	/// The working directory the development server starts in.
	#[arg(long = "Directory", env = DirEnv, default_value = DirectoryDefault)]
	pub Directory:PathBuf,

	/// The build profile the run resolves.
	#[arg(long = "Profile", short = 'p', env = ProfileEnv,
		default_value = ProfileDefault)]
	pub Profile:String,

	/// Rebuild and restart the development server on a change.
	#[arg(long = "HotReload", env = HotReloadEnv, default_value = "true")]
	pub HotReload:bool,

	/// Watch the tree while the development server runs.
	#[arg(long = "Watch", env = WatchEnv, default_value = "true")]
	pub Watch:bool,

	/// The port the live-reload client connects to.
	#[arg(long = "LiveReloadPort", env = LiveReloadPortEnv,
		default_value = "3001")]
	pub LiveReloadPort:u16,

	/// Override the workbench type.
	#[arg(long = "Workbench", short = 'w', env = WorkbenchEnv)]
	pub Workbench:Option<String>,

	/// Run in debug mode with the additional logging it implies.
	#[arg(long = "Debug", env = DebugEnv)]
	pub Debug:Option<String>,

	/// The log level of the run.
	#[arg(long = "Level", short = 'l', env = LevelEnv)]
	pub Level:Option<String>,

	/// The Node.js environment, development or production.
	#[arg(long = "NodeEnvironment", env = NodeEnv)]
	pub NodeEnvironment:Option<String>,

	/// The Node.js version to use.
	#[arg(long = "NodeVersion", env = NodeVersionEnv)]
	pub NodeVersion:Option<String>,

	/// The dependency source.
	#[arg(long = "Dependency", env = DependencyEnv)]
	pub Dependency:Option<String>,

	/// Override environment variables as `KEY=VALUE`; repeatable.
	#[arg(
		long = "Env",
		value_parser = KeyValue::Fn::<String, String>,
		action = clap::ArgAction::Append
	)]
	pub Env:Vec<(String, String)>,

	/// Print every resolved value.
	#[arg(long = "Verbose", short = 'v')]
	pub Verbose:bool,

	/// Print the resolved configuration and run nothing.
	#[arg(long = "DryRun")]
	pub DryRun:bool,

	/// The run command and its arguments.
	#[arg(last = true)]
	pub Command:Vec<String>,
}
