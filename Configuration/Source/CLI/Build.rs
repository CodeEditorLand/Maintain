//! # CLI::Build: the build command's argument set
//!
//! ## What this is
//!
//! Every argument a configuration-driven build accepts — the subcommand enum
//! (`Enum`: build one profile, list the profiles, show one, validate one,
//! resolve one into its environment), the profile shortcut, and the global
//! overrides the build passes to the environment it hands its child.
//!
//! ## Why it exists
//!
//! The build parser is one struct, so the flag spellings live beside the
//! subcommands they qualify and a second entry point cannot invent its own
//! spelling of `--Profile` or `--DryRun`. The subcommands are one closed enum,
//! so the parser and the dispatcher that owns it cannot disagree about which
//! operations exist.
//!
//! ## What it refuses
//!
//! - A lowercase flag: every long name is written out in PascalCase.
//! - A private default: the profile validator is the shared parser in
//!   `Configuration::Parse`, so `--Profile` is validated the same way
//!   everywhere.
//! - A second environment model: the overrides are the same fields the build
//!   resolves, never a parallel table.
//! - A derived name: each variant states its `#[command(name = ...)]`.
//! - A profile that skips validation: every profile argument goes through
//!   `Configuration::Parse::Profile::Fn`.

use clap::{Parser, Subcommand};

use crate::Configuration::{
	Output::Format,
	Parse::{KeyValue, Profile},
};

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
	#[arg(long = "Profile", short = 'p', value_parser = Profile::Fn)]
	pub Profile:Option<String>,

	/// The configuration file the build reads.
	#[arg(long = "Config", short = 'c', global = true)]
	pub Config:Option<std::path::PathBuf>,

	/// Override the workbench type.
	#[arg(long = "Workbench", short = 'w', global = true)]
	pub Workbench:Option<String>,

	/// Override the Node.js version.
	#[arg(long = "NodeVersion", short = 'n', global = true)]
	pub NodeVersion:Option<String>,

	/// Override the Node.js environment.
	#[arg(long = "Environment", short = 'e', global = true)]
	pub Environment:Option<String>,

	/// Override the dependency source.
	#[arg(long = "Dependency", short = 'd', global = true)]
	pub Dependency:Option<String>,

	/// Override environment variables as `KEY=VALUE`; repeatable.
	#[arg(
		long = "Env",
		value_parser = KeyValue::Fn::<String, String>,
		global = true,
		action = clap::ArgAction::Append
	)]
	pub EnvironmentOverride:Vec<(String, String)>,

	/// Print the resolved configuration and build nothing.
	#[arg(long = "DryRun", global = true)]
	pub DryRun:bool,

	/// Print every resolved value.
	#[arg(long = "Verbose", short = 'v', global = true)]
	pub Verbose:bool,

	/// Merge the shell environment with the profile environment.
	#[arg(long = "MergeEnv", default_value = "true", global = true)]
	pub MergeEnvironment:bool,

	/// Arguments passed through to the build command.
	#[arg(last = true)]
	pub BuildArgs:Vec<String>,
}

/// The build subcommands.
#[derive(Subcommand, Debug, Clone)]
pub enum Enum {
	/// Execute a build with the specified profile.
	#[command(name = "Build")]
	Build {
		/// The build profile to use.
		#[arg(long = "Profile", short = 'p', value_parser = Profile::Fn)]
		Profile:String,

		/// Print the resolved configuration and build nothing.
		#[arg(long = "DryRun")]
		DryRun:bool,
	},

	/// List every available build profile.
	#[command(name = "ListProfiles")]
	ListProfiles {
		/// Show detailed information for each profile.
		#[arg(long = "Verbose", short = 'v')]
		Verbose:bool,
	},

	/// Show the details of one build profile.
	#[command(name = "ShowProfile")]
	ShowProfile {
		/// The profile to show.
		Profile:String,
	},

	/// Validate one build profile.
	#[command(name = "ValidateProfile")]
	ValidateProfile {
		/// The profile to validate.
		Profile:String,
	},

	/// Show the environment resolution of one profile.
	#[command(name = "Resolve")]
	Resolve {
		/// The profile to resolve.
		#[arg(long = "Profile", short = 'p')]
		Profile:String,

		/// The output format.
		#[arg(long = "Format", short = 'f', default_value = "Table")]
		Format:Format::Enum,
	},
}
