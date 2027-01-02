//! # Run::Setup::CLI: the configuration-driven run
//!
//! ## Contract
//!
//! - `Fn(Argument:&Struct, Subcommand:Option<Verb>) -> Type<()>`: load the
//!   configuration, dispatch a subcommand when one is given, otherwise run
//!   `Argument.Profile`; refuse when neither is given.
//! - `MUST` resolve the profile through `Build::Resolution::Plan::Resolve` for
//!   `Run`, `ShowProfile`, `ValidateProfile` and `Resolve`: alias, generated
//!   route, `-reactor` variation, Route row, Decision row, features, icon,
//!   output paths and generated-artifact validation have one owner, the same
//!   plan `Maintain Build` resolves.
//! - `MUST` layer the run environment once through `Dual`, then apply explicit
//!   flag overrides through `Overrides`, then publish the plan's Route/Decision
//!   pairs through `Plan::Context::Publish`, so the route keys (`LandRoute`,
//!   `LandPreset`, `Variant`, `Pack`, `Boot`, `Product`) are authoritative
//!   exactly as they are for `Build`.
//! - `MUST` default `Compiler` to `Rest`, apply the shared featureless-profile
//!   defaults (`NODE_ENV`, `NODE_VERSION`, `Bundle`, `Clean`, `Compile`),
//!   resolve `Build::Contract::Decision` and publish its `LandBundle*` pairs,
//!   and publish the
//!   `Increment`/`__INCREMENT__`/`__DEV__`/`__TRACK_DISPOSABLES__`/
//!   `__LAND_DEFINES__` environment exactly as `Build` does (mechanism: the
//!   shared `Build::Driver::CLI` helpers).
//! - `MUST` accept the union of the shell and build key vocabularies when
//!   `MergeEnvironment` is true, so the dev child receives every variable
//!   `Build` would receive.
//! - `MUST` stop before the child process when `DryRun` is true.
//! - `MUST` start Maintain's own polling watcher over the existing
//!   configuration inputs when the resolved environment enables hot reload or
//!   watch mode, refreshing `Target/Run/reload.signal` on a change and
//!   restarting the development child on the debounced change generation
//!   (mechanism: `RunWatcher::Attach` and
//!   `Runtime::Command::Stream::Supervised`).
//! - `MUST` pass `--HotReload`, `--Watch` and `--LiveReloadPort` to the child
//!   as `HOT_RELOAD`, `WATCH` and `LIVE_RELOAD_PORT`, overriding template,
//!   shell, profile and `--Env` layers (mechanism: `RunSwitch::Apply::Fn`).
//! - `MUST` build the Sky pages and materialize the embedded frontend
//!   (`Build::Driver::CLI::Environment::Prepare_Embedded_Frontend::Fn`) before
//!   `pnpm tauri dev`, so Tauri's `frontendDist` validation sees the same
//!   `Target/frontend` the build path prepares.
//! - `MUST` pass `--config <override>` to `pnpm tauri dev`, built by
//!   `Build::Driver::CLI::Stage::TauriConfigOverride::Fn`, so the dev child
//!   resolves the same per-host `frontendDist` and resource map as `Build`.
//! - Refuses a missing or unreadable configuration file when
//!   `Configuration::Load::Fn` fails (mechanism: `Result` mapped to
//!   `Enum::Refused`).
//! - Refuses an unknown profile name in `Launch::Run::Fn`, `Show`, `Validate`
//!   and `Resolve` through `Build::Resolution::Plan::Resolve` (mechanism: the
//!   one resolver's `Enum::Refused`).
//! - `MUST NOT` rename the printed header or the resolved-environment summary;
//!   they are the output contract.
//!
//! ## Limits
//!
//! - Does not write or migrate the configuration file.
//! - `List` omits profiles whose names start with neither `debug` nor
//!   `production`, `release` or `web`.
//!
//! Implementation detail: `Resolve::Dispatch::Fn`, `Launch::Run::Fn`,
//! `Resolve::Relevant::Fn` and `Launch::Execute::Fn` are the private steps of
//! the run; `List`, `Show`, `Validate`, `Resolve`, `Header`, `Print`, `Alias`,
//! `Dual` and `Overrides` live in `Configuration::Profile::CLI`.

pub mod Launch;

pub mod Resolve;

/// Run one configuration-driven development run, or one of its subcommands.
pub fn Fn(
	Argument: &ContractArgumentRow,

	Subcommand: Option<Verb>,
) -> ErrorResultType<()> {
	let ConfigPath = Argument
		.Config
		.clone()
		.unwrap_or_else(|| PathBuf::from(crate::Configuration::Load::Config_File));

	let Config = Configuration::Load::Fn(&ConfigPath).map_err(|Cause| {
		RuntimeErrorEnum::Refused(format!(
			"Failed to load configuration: {}",
			Cause
		))
	})?;

	match &Subcommand {
		Some(Command) => {
			return crate::Run::Setup::CLI::Resolve::Dispatch::Fn(
				Argument, Command, &Config,
			);
		},

		None => {},
	}

	match &Argument.Profile {
		Some(Name) => {
			return crate::Run::Setup::CLI::Launch::Run::Fn(
				Argument,
				Name,
				&Config,
				Argument.DryRun,
				Argument.HotReload,
			);
		},

		None => {},
	}

	Err(RuntimeErrorEnum::Refused(
		concat!(
			"No command specified. Use --Profile <name> to run or ",
			"--help for usage."
		)
		.to_string(),
	))
}

use std::path::PathBuf;

use colored::Colorize;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Command::Stream;

use crate::{
	CLI::Run::Contract::{
		Argument::ContractArgumentRow,
		Verb::ContractVerbEnumType as Verb,
	},
	Configuration,
	Configuration::Profile::ConfigurationProfileRow as Profile,
};
