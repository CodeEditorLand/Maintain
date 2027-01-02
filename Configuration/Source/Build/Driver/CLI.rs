//! # Build::Driver::CLI: the configuration-driven build
//!
//! ## Contract
//!
//! - `Fn(&Struct, Option<Verb>) -> Type<()>`: loads the optional configuration
//!   (default `.vscode/land-config.json`; an absent file uses an empty root so
//!   Route-record profiles still resolve), takes the per-store build lock
//!   (`Build::Transaction::Lock`, `Target/Build.lock`) for a real build (not a
//!   dry run or a subcommand), dispatches a subcommand or builds the named
//!   profile, merges the profile environment, resolves the constraint and
//!   selection when the profile declares features, and starts the legacy child
//!   build.
//! - `Build` runs `Codegen::Sync` before `Prepare` (skipped on `--DryRun`) so
//!   every generated TS mirror is derived by the build itself.
//! - `Prepare` computes the Wind input and output digests (`Compile_Wind`) and
//!   `Rest_Rewrite_Digest` before compiling, and keys the `Rest/Tree` reuse
//!   marker on `Product|LandBundleMode|wind-input=<Wind
//!   input>|wind-output=<Wind output>|<Rest rewrite>|test=<identity>` so an
//!   unchanged tree with current Wind/Target/IPC outputs skips `Compile_Wind`
//!   and the Rest producer, while a changed Wind source or stale/missing Wind
//!   output rebuilds; `<identity>` is the normalized
//!   `LandTestMode`/`LandTestRoots`/`LandTestHarness` contract
//!   (`Environment::Test_Build`), so the Rest tree always bundles the current
//!   Wind channel tables, the current Rewrite program/polyfill sources and the
//!   explicit test selection.
//! - `Execute(&str, &Configuration::MaintainConfigurationRow,
//!   &BBTreeMap<String, String>, &[String]) -> Type<()>`: builds Cocoon
//!   (`Compile_Cocoon`) when the route spawns the Cocoon extension host, then
//!   starts the `Maintain` binary with `Legacy -- <command>` and the resolved
//!   environment.
//! - `MUST` a dry run stop before the child process and write no store rows or
//!   receipts.
//! - `MUST` the profile environment be merged through
//!   `Configuration::Profile::CLI::Merge::Prepare::Fn` in layer order: template,
//!   shell when `MergeEnvironment`, profile and explicit `--Env`; then the
//!   `Compiler=Rest` default, supplied variant pairs, flag overrides and
//!   featureless defaults.
//! - Refuses an unknown profile name when the map lookup is `None` (mechanism:
//!   `Result` via `Enum::Refused`).
//! - Refuses a missing subcommand and profile when neither is given (mechanism:
//!   `match` and `Enum::Refused`).
//! - Refuses a constraint, plan, settle or receipt failure when the store call
//!   returns `Err` (mechanism: `Result` mapped to `Enum::Refused`).
//! - Refuses a `Rest/Tree` junction that is not closed after its producer runs
//!   when the store exists (mechanism: `Result` from
//!   `Store::Runtime::Junction::Close::Fn`); without a store the producer runs
//!   directly.
//! - `Relevant`: whether a key belongs to the build system, read from
//!   `Common::Environment::Keys::Build::Const`.
//!
//! ## Limits
//!
//! - Does not implement the Tauri or Rest build; it resolves a profile and
//!   invokes the child binaries.
//! - Does not write the constraint or selection when `Target/Knowledge.redb` is
//!   absent.
//! - `Resolve` honours every `ConfigurationCore::Output::Format` value: `Table`
//!   prints the human report, `JSON` one JSON object and `Env` sorted shell
//!   assignments.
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
//! `Prepare_Embedded_Frontend` are `pub(crate)` and shared with
//! `Run::Setup::CLI`;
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
pub fn Fn(
	Argument: &BuildArgumentRow,

	Subcommand: Option<Verb>,
) -> ErrorResultType<()> {
	let ConfigPath = Argument
		.Config
		.clone()
		.unwrap_or_else(|| PathBuf::from(crate::Configuration::Load::Config_File));

	let Config = match Configuration::Load::Fn(&ConfigPath) {
		Ok(Config) => Config,

		Err(_Cause) if Argument.Config.is_none() && !ConfigPath.exists() => {
			// The Route record is the single source of profiles; a missing
			// legacy land-config.json is an empty root, not a build refusal.
			Configuration::MaintainConfigurationRow {
				Version: String::new(),

				Workbench: None,

				Features: None,

				Binary: None,

				Profiles: BBTreeMap::new(),

				Templates: None,

				EnvironmentPrefixes: None,

				BuildCommands: None,

				EnvironmentVariables: None,

				CLI: None,
			}
		},

		Err(Cause) => {
			return Err(RuntimeErrorEnum::Refused(format!(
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
			let LandRoot = ::Runtime::Root::Fn::Fn()?;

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

	Err(RuntimeErrorEnum::Refused(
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

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::{
	Build::Driver::CLI::{
		Compile::{
			Compile_Cocoon::Fn as Compile_Cocoon,
			Compile_Wind::Fn as Compile_Wind,
			Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest,
		},
		Environment::{
			Featureless_Defaults::Fn as Featureless_Defaults,
			Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend,
			Publish_Environment::Fn as Publish_Environment,
			Relevant::Fn as Relevant,
			Web::Fn as Web,
		},
		Producer::Rest_Producer::ProducerRest_Producer as Rest_Producer,
		Resolve::{
			Build::Fn as Build,
			Dispatch::Fn as Dispatch,
			VariantBuild::Fn as VariantBuild,
		},
		Size::Size::Fn as Size,
		Stage::{
			Execute::Fn as Execute,
			Prepare::Fn as Prepare,
			Server::Fn as Server,
			TauriConfigOverride::Fn as TauriConfigOverride,
		},
	},
	CLI::Build::{Argument::BuildArgumentRow, Verb::BuildVerbEnum as Verb},
	Configuration,
	Configuration::Profile::ConfigurationProfileRow as Profile,
};
