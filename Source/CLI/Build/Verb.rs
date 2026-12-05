
//! # CLI::Build::Verb: the build subcommands
//!
//! ## What this is
//!
//! The five build subcommands: build one profile, list the profiles, show
//! one, validate one, and resolve one into its environment.
//!
//! ## Why it exists
//!
//! The subcommands are one closed enum, so the build parser and the
//! dispatcher that owns it cannot disagree about which operations exist.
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

/// The build subcommands.
#[derive(Subcommand, Debug, Clone)]
pub enum Enum {
	/// Execute a build with the specified profile.
	#[command(name = "Build")]
	Build {
		/// The build profile to use.
		#[arg(long = "Profile", short = 'p', value_parser = Profile::Fn)]
		Profile: String,

		/// Print the resolved configuration and build nothing.
		#[arg(long = "DryRun")]
		DryRun: bool,
	},

	/// List every available build profile.
	#[command(name = "ListProfiles")]
	ListProfiles {
		/// Show detailed information for each profile.
		#[arg(long = "Verbose", short = 'v')]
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
		#[arg(long = "Profile", short = 'p')]
		Profile: String,

		/// The output format.
		#[arg(long = "Format", short = 'f', default_value = "Table")]
		Format: Format::Enum,
	},
}
