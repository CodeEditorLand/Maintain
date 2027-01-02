//! # CLI::Run::Contract::Verb: the run subcommands
//!
//! ## Contract
//!
//! - `ContractVerbEnumType`: the closed set of five development-run
//!   subcommands: `Run`, `ListProfiles`, `ShowProfile`, `ValidateProfile` and
//!   `Resolve`; the four shared profile-inspection vertices flatten
//!   `Configuration::Profile::CLI::Selection` args and map to its typed
//!   `Command`.
//! - `MUST` each variant state its `#[command(name = ...)]` and every long flag
//!   be PascalCase.
//! - Refuses a malformed profile in the `Run` subcommand when clap parses it
//!   (mechanism: `value_parser = Profile::Fn`).
//!
//! ## Limits
//!
//! - Does not validate the profile names of `ShowProfile`, `ValidateProfile` or
//!   `Resolve`; those take plain `String` arguments.
//! - Does not execute the subcommands; `Inspect::Dispatch::Fn` owns shared
//!   dispatch and `CLI::Run::Contract::Dispatch::Fn` owns the unique Run arm.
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
		#[command(flatten)]
		Args: ListProfilesArgs,
	},

	/// Show the details of one run profile.
	#[command(name = "ShowProfile")]
	ShowProfile {
		#[command(flatten)]
		Args: ShowProfileArgs,
	},

	/// Validate one run profile.
	#[command(name = "ValidateProfile")]
	ValidateProfile {
		#[command(flatten)]
		Args: ValidateProfileArgs,
	},

	/// Show the environment resolution of one profile.
	#[command(name = "Resolve")]
	Resolve {
		#[command(flatten)]
		Args: ResolveArgs,
	},
}

impl ContractVerbEnumType {
	/// Map one shared profile-inspection vertex to its typed command.
	pub(crate) fn Selection(&self) -> Option<Selection::Command> {
		Some(match self {
			Self::ListProfiles { Args } => {
				Selection::Command::ListProfiles { Verbose: Args.Verbose }
			},

			Self::ShowProfile { Args } => Selection::Command::ShowProfile {
				Profile: Args.Profile.clone(),
			},

			Self::ValidateProfile { Args } => Selection::Command::ValidateProfile {
				Profile: Args.Profile.clone(),
			},

			Self::Resolve { Args } => Selection::Command::Resolve {
				Profile: Args.Profile.clone(),
				Format: Args.Format.clone(),
			},

			_ => return None,
		})
	}
}

use clap::Subcommand;
use ::ConfigurationCore::Parse::Profile;
use crate::Configuration::Profile::CLI::Selection;
use crate::Configuration::Profile::CLI::Selection::{
	ListProfilesArgs,
	ResolveArgs,
	ShowProfileArgs,
	ValidateProfileArgs,
};
