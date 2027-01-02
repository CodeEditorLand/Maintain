//! # Configuration::Profile::CLI::Selection: shared profile-inspection args and commands
//!
//! ## Contract
//!
//! - `ListProfilesArgs`, `ShowProfileArgs`, `ValidateProfileArgs`, `ResolveArgs`:
//!   the one clap argument sets Build and Run share for the four profile
//!   inspection subcommands.
//! - `Command`: the typed non-clap command consumed by the one dispatch owner
//!   `Inspect::Dispatch::Fn`; `Mode` (`Build`/`Run`) selects the caller-specific
//!   title, indentation and route wrapper.
//! - `MUST` preserve every long/short flag, alias, default value and help text
//!   from the previous duplicated Build/Run vertices.
//!
//! ## Limits
//!
//! - Mapping from each CLI verb enum to `Command` stays on that enum
//!   (`Selection()`); unique Build (`Build`, `Plan`, `Package`) and Run (`Run`)
//!   variants stay local.
//! - No parser/dispatch of its own beyond the typed data.

/// Shared `ListProfiles` arguments.
#[derive(clap::Args, Debug, Clone)]
pub struct ListProfilesArgs {
	/// Show detailed information for each profile.
	#[arg(long = "Verbose", short = 'v', alias = "verbose")]
	pub Verbose: bool,
}

/// Shared `ShowProfile` arguments.
#[derive(clap::Args, Debug, Clone)]
pub struct ShowProfileArgs {
	/// The profile to show.
	pub Profile: String,
}

/// Shared `ValidateProfile` arguments.
#[derive(clap::Args, Debug, Clone)]
pub struct ValidateProfileArgs {
	/// The profile to validate.
	pub Profile: String,
}

/// Shared `Resolve` arguments.
#[derive(clap::Args, Debug, Clone)]
pub struct ResolveArgs {
	/// The profile to resolve.
	#[arg(long = "Profile", short = 'p', alias = "profile")]
	pub Profile: String,

	/// The output format.
	#[arg(
		long = "Format",
		short = 'f',
		default_value = "Table",
		alias = "format"
	)]
	pub Format: Format::OutputFormat,
}

/// Caller mode selecting the shared dispatch presentation context.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
	Build,
	Run,
}

/// The shared typed profile-inspection command.
#[derive(Clone, Debug)]
pub enum Command {
	ListProfiles { Verbose: bool },
	ShowProfile { Profile: String },
	ValidateProfile { Profile: String },
	Resolve { Profile: String, Format: Format::OutputFormat },
}

use ::ConfigurationCore::Output::Format;
