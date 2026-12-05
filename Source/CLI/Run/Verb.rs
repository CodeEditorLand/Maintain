
//! # CLI::Run::Verb: the run subcommands
//!
//! ## What this is
//!
//! The five development-run subcommands: run one profile, list the profiles,
//! show one, validate one, and resolve one into its environment.
//!
//! ## Why it exists
//!
//! The subcommands are one closed enum, so the run parser and the dispatcher
//! that owns it cannot disagree about which operations exist.
//!
//! ## What it refuses
//!
//! - A lowercase command or flag spelling.
//! - A derived name: each variant states its `#[command(name = ...)]`.
//! - A profile that skips validation: every profile argument goes through
//!   `Configuration::Parse::Profile::Fn`.

use clap::Subcommand;

use crate::Configuration::Output::Format;
use crate::Configuration::Parse::Profile;

/// The development-run subcommands.
#[derive(Subcommand, Debug, Clone)]
pub enum Enum {
	/// Execute a development run with the specified profile.
	#[command(name = "Run")]
	Run {
		/// The run profile to use.
		#[arg(long = "Profile", short = 'p', value_parser = Profile::Fn)]
		Profile: String,

		/// Rebuild and restart the development server on a change.
		#[arg(long = "HotReload", default_value = "true")]
		HotReload: bool,

		/// Print the resolved configuration and run nothing.
		#[arg(long = "DryRun")]
		DryRun: bool,
	},

	/// List every available run profile.
	#[command(name = "ListProfiles")]
	ListProfiles {
		/// Show detailed information for each profile.
		#[arg(long = "Verbose", short = 'v')]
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
		#[arg(long = "Profile", short = 'p')]
		Profile: String,

		/// The output format.
		#[arg(long = "Format", short = 'f', default_value = "Table")]
		Format: Format::Enum,
	},
}
