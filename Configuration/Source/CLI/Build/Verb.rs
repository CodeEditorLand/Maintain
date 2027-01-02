//! # CLI::Build::Verb: the build subcommands
//!
//! ## Contract
//!
//! - `BuildVerbEnum`: the subcommands `Build`, `ListProfiles`, `ShowProfile`,
//!   `ValidateProfile`, `Resolve`, `Plan` and `Package`; the four shared
//!   profile-inspection vertices flatten `Configuration::Profile::CLI::Selection`
//!   args and map to its typed `Command`.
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
		#[command(flatten)]
		Args: ListProfilesArgs,
	},

	/// Show the details of one build profile.
	#[command(name = "ShowProfile")]
	ShowProfile {
		#[command(flatten)]
		Args: ShowProfileArgs,
	},

	/// Validate one build profile.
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

impl BuildVerbEnum {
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
