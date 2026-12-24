//! # CLI::Run::Contract::Verb: the run subcommands
//!
//! ## Contract
//!
//! - `Enum`: the closed set of five development-run subcommands: `Run`,
//!   `ListProfiles`, `ShowProfile`, `ValidateProfile` and `Resolve`.
//! - `MUST` each variant state its `#[command(name = ...)]` and every long flag
//!   be PascalCase.
//! - Refuses a malformed profile in the `Run` subcommand when clap parses it
//!   (mechanism: `value_parser = Profile::Fn`).
//!
//! ## Limits
//!
//! - Does not validate the profile names of `ShowProfile`, `ValidateProfile` or
//!   `Resolve`; those take plain `String` arguments.
//! - Does not execute the subcommands; `CLI::Run::Contract::Dispatch::Fn` owns dispatch.
//!
//! Because: the subcommands are one closed enum, so the run parser and the
//! dispatcher cannot disagree about which operations exist.

use clap::Subcommand;

use crate::Configuration::{Output::Format, Parse::Profile};

/// The development-run subcommands.
#[derive(Subcommand, Debug, Clone)]
pub enum Enum {
	/// Execute a development run with the specified profile.
	#[command(name = "Run")]
	Run {
		/// The run profile to use.
		#[arg(long = "Profile", short = 'p', value_parser = Profile::Fn)]
		Profile:String,

		/// Rebuild and restart the development server on a change.
		#[arg(long = "HotReload", default_value = "true")]
		HotReload:bool,

		/// Print the resolved configuration and run nothing.
		#[arg(long = "DryRun")]
		DryRun:bool,
	},

	/// List every available run profile.
	#[command(name = "ListProfiles")]
	ListProfiles {
		/// Show detailed information for each profile.
		#[arg(long = "Verbose", short = 'v')]
		Verbose:bool,
	},

	/// Show the details of one run profile.
	#[command(name = "ShowProfile")]
	ShowProfile {
		/// The profile to show.
		Profile:String,
	},

	/// Validate one run profile.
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
