//! # Build::Driver::CLI: the configuration-driven build
//!
//! ## Contract
//!
//! - `Fn(&Struct, Option<Verb>) -> Type<()>`: loads the optional configuration
//!   (default `.vscode/land-config.json`; an absent file uses an empty root so
//!   Route-record profiles still resolve), takes the per-store build lock
//!   (`Build::Transaction::Lock`, `Target/Build.lock`) for a real build (not a dry run or a
//!   subcommand), dispatches a subcommand or builds the named profile, merges
//!   the profile environment, resolves the constraint and selection when the
//!   profile declares features, and starts the legacy child build.
//! - `Build` runs `Codegen::Sync` before `Prepare` (skipped on `--DryRun`) so
//!   every generated TS mirror is derived by the build itself.
//! - `Prepare` compiles Wind first (`Compile_Wind`) and keys the `Rest/Tree`
//!   reuse marker on `Product|Wind_IPC_Digest|Rest_Rewrite_Digest`
//!   (`Wind_IPC_Digest`, `Rest_Rewrite_Digest`), so the Rest tree always
//!   bundles the current Wind channel tables and the current Rewrite
//!   program/polyfill sources.
//! - `Execute(&str, &Configuration::Struct, &HashMap<String, String>,
//!   &[String]) -> Type<()>`: builds Cocoon (`Compile_Cocoon`) when the route
//!   spawns the Cocoon extension host, then starts the `Maintain` binary with
//!   `Legacy -- <command>` and the resolved environment.
//! - `MUST` a dry run stop before the child process and write no store rows or
//!   receipts.
//! - `MUST` the profile environment be merged in layer order: compiler default,
//!   template, shell when `MergeEnvironment`, profile, CLI overrides.
//! - Refuses an unknown profile name when the map lookup is `None` (mechanism:
//!   `Result` via `Enum::Refused`).
//! - Refuses a missing subcommand and profile when neither is given (mechanism:
//!   `match` and `Enum::Refused`).
//! - Refuses a constraint, plan, settle or receipt failure when the store call
//!   returns `Err` (mechanism: `Result` mapped to `Enum::Refused`).
//! - Refuses a `Rest/Tree` junction that is not closed after its producer runs
//!   when the store exists (mechanism: `Result` from `Store::Runtime::Junction::Close::Fn`);
//!   without a store the producer runs directly.
//! - `Relevant`: whether a key belongs to the build system, read from
//!   `Common::Environment::Keys::Build::Const`.
//!
//! ## Limits
//!
//! - Does not implement the Tauri or Rest build; it resolves a profile and
//!   invokes the child binaries.
//! - Does not write the constraint or selection when `Target/Knowledge.redb` is
//!   absent.
//! - Does not honour a non-default `Resolve` format; the format argument is
//!   ignored and the printed resolution is fixed.
//! - Does not own the build-key vocabulary; `Common::Environment::Keys` owns
//!   it.
//! - Does not select `tauri.conf.prod.json`: the tracked `tauri.conf.json` is
//!   the base config for every build and the per-host `--config` override
//!   (`TauriConfigOverride`) is the effective release and dev shape.
//!
//! Implementation detail: `Dispatch`, `Build`, `VariantBuild`, `Relevant`,
//! `Web`, `Server`, `Prepare`, `Compile_Cocoon` and `Rest_Producer` are the
//! private steps `Fn` and `Execute` use; `TauriConfigOverride`,
//! `Featureless_Defaults`, `Publish_Environment` and
//! `Prepare_Embedded_Frontend` are `pub(crate)` and shared with `Run::Setup::CLI`
//! and `Run::Lifecycle::Process::Orchestrate`;
//! `List`,
//! `Show`, `Validate`, `Resolve`, `Header`, `Print`, `Alias`, `Command`,
//! `Dual`, `Overrides` and `Print_Workbench` live in
//! `Configuration::Profile::CLI`; `Execute` is `pub(crate)` and is also called
//! by `Build::Driver::Export`.

/// Run one configuration-driven build, or one of its subcommands.
///
/// # Errors
///
/// Returns `Enum::Refused` when the configuration cannot be loaded, a
/// subcommand or profile is missing or unknown, or a constraint, plan, store
/// write, settle, receipt, junction or child build fails; `Enum::Command` when
/// the current directory or child process cannot be resolved.
pub fn Fn(Argument:&Struct, Subcommand:Option<Verb>) -> Type<()> {
	let ConfigPath = Argument
		.Config
		.clone()
		.unwrap_or_else(|| PathBuf::from(".vscode/land-config.json"));

	let Config = match Configuration::Load::Fn(&ConfigPath) {
		Ok(Config) => Config,

		Err(_Cause) if Argument.Config.is_none() && !ConfigPath.exists() => {
			// The Route record is the single source of profiles; a missing
			// legacy land-config.json is an empty root, not a build refusal.
			Configuration::Struct {
				Version:String::new(),

				Workbench:None,

				Features:None,

				Binary:None,

				Profiles:HashMap::new(),

				Templates:None,

				EnvironmentPrefixes:None,

				BuildCommands:None,

				EnvironmentVariables:None,

				CLI:None,
			}
		},

		Err(Cause) => {
			return Err(Enum::Refused(format!(
				"Failed to load configuration: {}",
				Cause
			)));
		},
	};

	// R15: one real build per store. A second `Maintain Build` is refused here,
	// naming the lock owner, instead of contending on `Knowledge.redb`
	// mid-ingest.
	let _BuildLock = match (Subcommand.is_none(), Argument.DryRun) {
		(true, false) => {
			let LandRoot = crate::Runtime::Root::Fn::Fn()?;

			Some(crate::Build::Transaction::Lock::Fn(&LandRoot)?)
		},

		_ => None,
	};

	match &Subcommand {
		Some(Command) => {
			return Dispatch(Argument, Command, &Config);
		},

		None => {},
	}

	if Argument.Variant.is_some() || Argument.Flavor.is_some() {
		return VariantBuild(Argument, &Config);
	}

	match &Argument.Profile {
		Some(Name) => {
			return Build(Argument, Name, &Config, Argument.DryRun);
		},

		None => {},
	}

	Err(Enum::Refused(
		concat!(
			"No command specified. Use --Profile <name> to build or ",
			"--help for usage."
		)
		.to_string(),
	))
}

pub mod Resolve;
pub mod Size;
pub mod Environment;
pub mod Stage;
pub mod Compile;
pub mod Producer;

use std::{collections::HashMap, path::PathBuf};
use colored::Colorize;
use crate::{
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::{
		Command::Stream,
		Error::{Enum, Result::Type},
	},
};

use crate::Build::Driver::CLI::Resolve::VariantBuild::Fn as VariantBuild;
use crate::Build::Driver::CLI::Resolve::Dispatch::Fn as Dispatch;
use crate::Build::Driver::CLI::Resolve::Build::Fn as Build;
use crate::Build::Driver::CLI::Size::Size::Fn as Size;
use crate::Build::Driver::CLI::Size::Dir_Bytes::Fn as Dir_Bytes;
use crate::Build::Driver::CLI::Environment::Relevant::Fn as Relevant;
use crate::Build::Driver::CLI::Environment::Featureless_Defaults::Fn as Featureless_Defaults;
use crate::Build::Driver::CLI::Environment::Publish_Environment::Fn as Publish_Environment;
use crate::Build::Driver::CLI::Environment::Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend;
use crate::Build::Driver::CLI::Environment::Web::Fn as Web;
use crate::Build::Driver::CLI::Stage::Server::Fn as Server;
use crate::Build::Driver::CLI::Stage::Prepare::Fn as Prepare;
use crate::Build::Driver::CLI::Compile::Compile_Cocoon::Fn as Compile_Cocoon;
use crate::Build::Driver::CLI::Compile::Compile_Wind::Fn as Compile_Wind;
use crate::Build::Driver::CLI::Compile::Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest;
use crate::Build::Driver::CLI::Compile::Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources;
use crate::Build::Driver::CLI::Compile::Wind_IPC_Digest::Fn as Wind_IPC_Digest;
use crate::Build::Driver::CLI::Producer::Rest_Producer::Struct as Rest_Producer;
use crate::Build::Driver::CLI::Stage::Execute::Fn as Execute;
use crate::Build::Driver::CLI::Stage::Stage_Sidecar::Fn as Stage_Sidecar;
use crate::Build::Driver::CLI::Stage::TauriConfigOverride::Fn as TauriConfigOverride;
use crate::Build::Driver::CLI::Resolve::Route_Profiles::Fn as Route_Profiles;
use crate::Build::Driver::CLI::Resolve::Route_Show::Fn as Route_Show;
