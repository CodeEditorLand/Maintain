//! # CLI::Run::Contract::Argument: the run command's argument set
//!
//! ## Contract
//!
//! - `ContractArgumentRow`: the clap argument set for one configuration-driven
//!   run: the optional `Verb::Enum` subcommand, the profile shortcut, the
//!   shared global overrides and the run-only `HotReload`, `Watch` and
//!   `LiveReloadPort` switches. The three switches are written to the child
//!   environment as `HOT_RELOAD`, `WATCH` and `LIVE_RELOAD_PORT`. The shared
//!   root flags come from `Configuration::Profile::CLI::Shared_Arguments`;
//!   this parser lists only its unique fields.
//! - `MUST` every long flag be PascalCase and shared flags keep the same
//!   spelling as the build parser.
//! - Refuses a malformed profile name or `KEY=VALUE` override when clap parses
//!   them (mechanism: `value_parser = Profile::Fn` / `KeyValue::Fn`).
//!
//! ## Limits
//!
//! - Does not validate profiles beyond the parser, and does not dispatch the
//!   run; `CLI::Run::Contract::Dispatch::Fn` owns dispatch.
//! - Does not define the subcommands; `CLI::Run::Contract::Verb::Enum` owns
//!   them.
//!
//! Because: the run parser is one struct, so `--HotReload` and
//! `--LiveReloadPort` exist once and the dispatcher cannot be handed a
//! second, divergent set.

Shared_Argument_Row! {
	/// The argument set of one configuration-driven development run.
	#[derive(Parser, Debug, Clone)]
	#[command(
		name = "Run",
		author,
		version,
		about = "Land run system: configuration-driven development runs",
		long_about = concat!(
			"A configuration-driven run system that triggers development ",
			"runs through Cargo instead of shell scripts. Reads the ",
			"configuration from .vscode/land-config.json and supports ",
			"multiple run profiles with hot reload."
		)
	)]
	pub struct ContractArgumentRow {
		command: Verb::ContractVerbEnumType,
		command_doc: "The run subcommand, or the profile shortcut when it is omitted.",
		profile_doc: "The run profile to use.",
		config_doc: "The configuration file the run reads.",
		dry_run_doc: "Print the resolved configuration and run nothing.",
		after_config: {},
		after_env: {
			/// Rebuild and restart the development server on a change.
			#[arg(long = "HotReload", default_value = "true", global = true, aliases = ["hotreload", "hot-reload"])]
			pub HotReload: bool,

			/// Watch the tree while the development server runs.
			#[arg(
				long = "Watch",
				default_value = "true",
				global = true,
				alias = "watch"
			)]
			pub Watch: bool,

			/// The port the live-reload client connects to.
			#[arg(long = "LiveReloadPort", default_value_t = ::RunSwitch::DefaultLiveReloadPort::Const, global = true, aliases = ["livereloadport", "live-reload-port"])]
			pub LiveReloadPort: u16,
		},
		after_shared: {
			/// Arguments passed through to the run command.
			#[arg(last = true)]
			pub RunArgs: Vec<String>,
		},
	}
}

use clap::Parser;
use ::ConfigurationCore::Parse::{KeyValue, Profile};

use crate::CLI::Run::Contract::Verb;

use crate::Configuration::Profile::CLI::Shared_Arguments::Shared_Argument_Row;
