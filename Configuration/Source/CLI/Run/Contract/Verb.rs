//! # CLI::Run::Contract::Verb: the run subcommands
//!
//! ## Contract
//!
//! - `ContractVerbEnumType`: the closed set of five development-run
//!   subcommands: `Run`, `ListProfiles`, `ShowProfile`, `ValidateProfile` and
//!   `Resolve`.
//! - `MUST` each variant state its `#[command(name = ...)]` and every long flag
//!   be PascalCase.
//! - Refuses a malformed profile in the `Run` subcommand when clap parses it
//!   (mechanism: `value_parser = Profile::Fn`).
//!
//! ## Limits
//!
//! - Does not validate the profile names of `ShowProfile`, `ValidateProfile` or
//!   `Resolve`; those take plain `String` arguments.
//! - Does not execute the subcommands; `CLI::Run::Contract::Dispatch::Fn` owns
//!   dispatch.
//!
//! Because: the subcommands are one closed enum, so the run parser and the
//! dispatcher cannot disagree about which operations exist.

/// The development-run subcommands.
#[derive(Subcommand, Debug, Clone)]
pub enum ContractVerbEnumType {
	/// Execute a development run with the specified profile.
	#[command(name = "Run")]
	Run {
		/// The run profile to use.
		#[arg(long = "Profile", short = 'p', value_parser = Profile::Fn, alias = "profile")]
		Profile: String,

		/// Rebuild and restart the development server on a change.
		#[arg(long = "HotReload", default_value = "true", aliases = ["hotreload", "hot-reload"])]
		HotReload: bool,

		/// Print the resolved configuration and run nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun: bool,
	},

	/// List every available run profile.
	#[command(name = "ListProfiles")]
	ListProfiles {
		/// Show detailed information for each profile.
		#[arg(long = "Verbose", short = 'v', alias = "verbose")]
		Verbose: bool,
	},

	/// Show the details of one run profile.
	#[command(name = "ShowProfile")]
	ShowProfile {
		/// The profile to show.
		Profile: String,
	},

	/// Validate one run profile.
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
}

use clap::Subcommand;
use ::ConfigurationCore::{Output::Format, Parse::Profile};
