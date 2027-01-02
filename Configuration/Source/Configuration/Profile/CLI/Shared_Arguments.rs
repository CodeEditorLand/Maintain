//! # Configuration::Profile::CLI::Shared_Arguments: one owner for the root clap flags Build and Run share
//!
//! ## Contract
//!
//! - `Shared_Argument_Row!`: expand a clap `Parser` struct with the shared root
//!   flags (`Profile`, `Config`, `Workbench`, `NodeVersion`, `Environment`,
//!   `Dependency`, `Env`, `DryRun`, `Verbose`, `MergeEnv`) in their original
//!   order, preserving each caller's flag help text and allowing caller-owned
//!   fields between `Config`, `Env` and `MergeEnv`.
//! - `MUST` keep every shared long/short flag, alias, default, `global`
//!   attribute and help text exactly as the duplicated Build/Run parsers had.
//!
//! ## Limits
//!
//! - Does not own the unique Build (`Build`, `Variant`, `Flavor`, `Test`,
//!   `TestRoots`, `Package`, ...) or Run (`Run`, `HotReload`, `Watch`,
//!   `LiveReloadPort`, ...) fields; callers place them in their slots.
//! - Does not parse flags itself; clap derives the parser from the expanded
//!   struct.

/// Expand a Build/Run clap parser struct with the shared root flags.
macro_rules! Shared_Argument_Row {
	(
		$(#[$Meta:meta])*
		pub struct $Name:ident {
			command: $Command:ty,
			command_doc: $CommandDoc:literal,
			profile_doc: $ProfileDoc:literal,
			config_doc: $ConfigDoc:literal,
			dry_run_doc: $DryRunDoc:literal,
			after_config: { $($AfterConfig:tt)* },
			after_env: { $($AfterEnv:tt)* },
			after_shared: { $($AfterShared:tt)* } $(,)?
		}
	) => {
		$(#[$Meta])*
		pub struct $Name {
			#[doc = $CommandDoc]
			#[command(subcommand)]
			pub Command: Option<$Command>,

			#[doc = $ProfileDoc]
			#[arg(long = "Profile", short = 'p', value_parser = Profile::Fn, alias = "profile")]
			pub Profile: Option<String>,

			#[doc = $ConfigDoc]
			#[arg(long = "Config", short = 'c', global = true, alias = "config")]
			pub Config: Option<std::path::PathBuf>,

			$($AfterConfig)*

			/// Override the workbench type.
			#[arg(long = "Workbench", short = 'w', global = true, alias = "workbench")]
			pub Workbench: Option<String>,

			/// Override the Node.js version.
			#[arg(long = "NodeVersion", short = 'n', global = true, aliases = ["nodeversion", "node-version"])]
			pub NodeVersion: Option<String>,

			/// Override the Node.js environment.
			#[arg(
				long = "Environment",
				short = 'e',
				global = true,
				alias = "environment"
			)]
			pub Environment: Option<String>,

			/// Override the dependency source.
			#[arg(
				long = "Dependency",
				short = 'd',
				global = true,
				alias = "dependency"
			)]
			pub Dependency: Option<String>,

			/// Override environment variables as `KEY=VALUE`; repeatable.
			#[arg(
				long = "Env",
				value_parser = KeyValue::Fn::<String, String>,
				global = true,
				action = clap::ArgAction::Append,
				alias = "env"
			)]
			pub EnvironmentOverride: Vec<(String, String)>,

			$($AfterEnv)*

			#[doc = $DryRunDoc]
			#[arg(long = "DryRun", global = true, aliases = ["dryrun", "dry-run"])]
			pub DryRun: bool,

			/// Print every resolved value.
			#[arg(long = "Verbose", short = 'v', global = true, alias = "verbose")]
			pub Verbose: bool,

			/// Merge the shell environment with the profile environment.
			#[arg(long = "MergeEnv", default_value = "true", global = true, aliases = ["mergeenv", "merge-env"])]
			pub MergeEnvironment: bool,

			$($AfterShared)*
		}
	};
}

pub(crate) use Shared_Argument_Row;
