//! # CLI::Build::Verb: the build subcommands
//!
//! ## Contract
//!
//! - `BuildVerbEnum`: the six subcommands `Build`, `ListProfiles`,
//!   `ShowProfile`, `ValidateProfile`, `Resolve`, `Plan` and `Package`.
//! - `MUST` every long flag and command name be written out in PascalCase; no
//!   `rename_all`.
//! - Refuses an invalid `--Profile` when
//!   `ConfigurationCore::Parse::Profile::Fn` returns `Err` (mechanism: clap
//!   `value_parser`).

/// The build subcommands.
#[derive(Subcommand, Debug, Clone)]
pub enum BuildVerbEnum {
	/// Execute a build with the specified profile.
	#[command(name = "Build")]
	Build {
		/// The build profile to use.
		#[arg(long = "Profile", short = 'p', value_parser = Profile::Fn, alias = "profile")]
		Profile: String,

		/// Print the resolved configuration and build nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun: bool,
	},

	/// List every available build profile.
	#[command(name = "ListProfiles")]
	ListProfiles {
		/// Show detailed information for each profile.
		#[arg(long = "Verbose", short = 'v', alias = "verbose")]
		Verbose: bool,
	},

	/// Show the details of one build profile.
	#[command(name = "ShowProfile")]
	ShowProfile {
		/// The profile to show.
		Profile: String,
	},

	/// Validate one build profile.
	#[command(name = "ValidateProfile")]
	ValidateProfile {
		/// The profile to validate.
		Profile: String,
	},

	/// Show the environment resolution of one profile.
	#[command(name = "Resolve")]
	Resolve {
		/// The profile to resolve.
		#[arg(long = "Profile", short = 'p', alias = "profile")]
		Profile: String,

		/// The output format.
		#[arg(
			long = "Format",
			short = 'f',
			default_value = "Table",
			alias = "format"
		)]
		Format: Format::OutputFormat,
	},

	/// Print the canonical JSON build plan for one generated profile.
	#[command(name = "Plan")]
	Plan {
		/// The generated profile to plan.
		#[arg(long = "Profile", short = 'p', alias = "profile")]
		Profile: String,
	},

	/// Emit, verify or project a portable package manifest.
	#[command(name = "Package")]
	Package {
		/// The package-manifest operation.
		#[command(subcommand)]
		Command: crate::Build::Package::CLI::Verb::CLIVerbEnumType,
	},
}

use clap::Subcommand;
use ::ConfigurationCore::{Output::Format, Parse::Profile};
