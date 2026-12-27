//! # Run::Lifecycle::Process::Orchestrate: the development run itself
//!
//! ## Contract
//!
//! - `Fn(Argument:&Argument) -> Type<()>`: resolve the environment from the
//!   profile and shell with `Argument.Environment` overrides, default
//!   `Compiler` to `Rest`, merge the Route record's env pairs and the shared
//!   featureless defaults, resolve `Build::Contract::Decision` and publish its
//!   `LandBundle*` pairs, validate the environment, print the header and switch
//!   lines, stop on `DryRun`, publish the `Increment`/define globals, then
//!   start the chosen command with the resolved environment.
//! - `MUST` warn on every validation message and return
//!   `Err(Enum::InvalidConfig)` before any child starts when validation reports
//!   any problem (mechanism: `match ValidationErrors.is_empty()`).
//! - `MUST` print the dry-run line and return `Ok(())` without starting a child
//!   when `Argument.DryRun` is true (mechanism: `match Argument.DryRun`).
//! - `MUST` use `Argument.Command` when non-empty, else `pnpm tauri dev` when
//!   `RunConfig::IsDebug()` is true and `pnpm dev` otherwise (mechanism: the
//!   `match` in `Setup::Determine::Fn`).
//! - `MUST` merge the Route record's env pairs before the command runs, and
//!   append `--config <override>` from
//!   `Build::Driver::CLI::Stage::TauriConfigOverride::Fn` when the command is
//!   `pnpm tauri dev`, so the dev child resolves the same per-host
//!   `frontendDist` and resource map as `Build`.
//! - `MUST` build the Sky pages and materialize the embedded frontend
//!   (`Build::Driver::CLI::Environment::Prepare_Embedded_Frontend::Fn`) before
//!   `pnpm tauri dev`, and publish the same `Increment`/define globals
//!   (`Build::Driver::CLI::Environment::Publish_Environment::Fn`) as `Build`.
//! - `MUST` give the child the resolved map plus `MAINTAIN_RUN_MODE=true`,
//!   inherit stdin, stdout and stderr, and return `Err(Enum::ProcessStart)` on
//!   a failed spawn or `Err(Enum::ProcessExit(Code))` on a non-zero exit
//!   (mechanism: `Command::envs`/`.env`, `map_err`, `match Status.success()`).
//! - `MUST` publish `--HotReload`, `--Watch` and `--LiveReloadPort` into the
//!   child environment as `HOT_RELOAD`, `WATCH` and `LIVE_RELOAD_PORT`
//!   (mechanism: `Run::Values::Environment::Switch::Apply::Fn`).
//! - `MUST` start Maintain's own polling watcher over the existing
//!   configuration inputs when `HotReload` or `Watch` is enabled, refreshing
//!   `Target/Run/reload.signal` on a change and restarting the development
//!   child on the debounced change generation (mechanism:
//!   `Launch::Watcher::Attach::Fn` and `Runtime::Command::Supervise::Fn`).
//! - `MUST` keep the plain wait when neither switch is enabled: no watcher is
//!   attached and no supervisor is started (mechanism: the `Reload` `Option` in
//!   `Fn` and the `None` arm of `Launch::Execute::Fn`).
//!
//! ## Limits
//!
//! - Does not time out or kill the child on its own; it waits for the child to
//!   exit. A detected configuration change restarts it under the bounded
//!   supervision policy while `HotReload` or `Watch` is enabled.
//! - Does not validate the environment itself;
//!   `Run::Values::Environment::Merge::Validate` owns the messages and any
//!   message stops the run.
//! - Does not merge the environment itself;
//!   `Run::Values::Environment::Merge::Resolve` owns the four layers.
//!
//! Implementation detail: `Setup::Header::Fn`, `Setup::Determine::Fn`,
//! `Setup::Tauri_Dev::Fn`, `Launch::Watcher::Attach::Fn` and
//! `Launch::Execute::Fn` are the private steps `Fn` performs.

pub mod Launch;

pub mod Setup;

/// Resolve the environment, validate it, and run the development server.
///
/// # Errors
///
/// Returns `Enum::InvalidConfig` when environment validation reports any
/// problem or when the Route record or the Tauri config override cannot be
/// resolved, `Enum::ProcessStart` when the command is empty or cannot be
/// spawned, and `Enum::ProcessExit` when the child exits non-zero.
pub fn Fn(Argument:&Argument) -> Type<()> {
	let mut EnvironmentVariables = Resolve::Fn(
		&Profile {
			Description:None,
			Environment:None,
			Name:Argument.Profile.clone(),
			RunConfig:None,
			Workbench:Argument.Workbench.clone(),
		},
		true,
		&Argument.Environment,
	)?;

	// The standalone entry parses the same switches as the configuration CLI;
	// write them into the child environment instead of only printing them.
	crate::Run::Values::Environment::Switch::Apply::Fn(
		&mut EnvironmentVariables,
		Argument.HotReload,
		Argument.Watch,
		Argument.LiveReloadPort,
	);

	// The compiler every profile uses unless a later layer says otherwise, as
	// in `Build`: a profile, a template or `--Env Compiler=...` still wins.
	EnvironmentVariables
		.entry("Compiler".to_string())
		.or_insert_with(|| "Rest".to_string());

	// The Route record is authoritative for the route keys, as in `Build`:
	// `TauriConfigOverride` selects the host from `LandPreset`/`Variant`/
	// `Product`/`TierSchemeAssets`, so the dev child must receive the same
	// route environment the build does.
	let LandRoot = crate::Runtime::Root::Fn::Fn()
		.map_err(|Cause| Enum::InvalidConfig(format!("route: {Cause}")))?;

	let Route = crate::Build::Resolution::Route::Profile::For_Profile::Fn(
		&LandRoot,
		&Argument.Profile,
	)
	.map_err(|Cause| Enum::InvalidConfig(format!("route: {Cause}")))?;

	if let Some(Row) = &Route {
		for (Key, Value) in
			crate::Build::Resolution::Route::Output::Env_Pairs::Fn(Row)
		{
			EnvironmentVariables.insert(Key.to_string(), Value);
		}
	}

	// The standalone run has no profile feature set, so give it the same
	// featureless defaults `Build` supplies without overriding a shell value
	// or `--Env` override.
	crate::Build::Driver::CLI::Environment::Featureless_Defaults::Fn(
		&Argument.Profile,
		false,
		&mut EnvironmentVariables,
	);

	let ValidationErrors = Validate::Fn(&EnvironmentVariables);

	match ValidationErrors.is_empty() {
		true => {},

		false => {
			for Message in ValidationErrors {
				Report::Warn("environment", Word::Fail, &Message);
			}

			return Err(Enum::InvalidConfig(
				"Environment validation failed".to_string(),
			));
		},
	}

	// Resolve the one Rest–Sky plan row and publish its LandBundle* pairs for
	// the dev child and Sky, as `Build` does.
	let Decision = crate::Build::Contract::Decision::Resolve::Fn(
		&Argument.Profile,
		Route.as_ref(),
		&EnvironmentVariables,
	)
	.map_err(|Cause| {
		Enum::InvalidConfig(format!("bundle decision: {Cause}"))
	})?;

	for (Key, Value) in
		crate::Build::Contract::Decision::Env_Pairs::Fn(&Decision)
	{
		EnvironmentVariables.insert(Key.to_string(), Value);
	}

	// Publish the explicit test-build axis as `Build` does; the standalone
	// run's profile and resolved decision decide whether test staging is
	// allowed.
	crate::Build::Driver::CLI::Environment::Test_Build::Publish(
		&Argument.Profile,
		Decision.Release,
		&mut EnvironmentVariables,
	)
	.map_err(|Cause| Enum::InvalidConfig(format!("test build: {Cause}")))?;

	let Config = RunConfig::New(Argument, EnvironmentVariables.clone());

	crate::Run::Lifecycle::Process::Orchestrate::Setup::Header::Fn(&Config);

	HotReload::Fn(Config.HotReload, Config.LiveReloadPort);

	Watch::Fn(Config.Watch);

	match Argument.DryRun {
		true => {
			Report::Line(
				Word::Note,
				&["Dry run mode - showing configuration without executing"],
			);

			return Ok(());
		},

		false => {},
	}

	let mut Command =
		crate::Run::Lifecycle::Process::Orchestrate::Setup::Determine::Fn(
			&Config,
		);

	// Publish the same provider-owned Increment and define globals `Build`
	// gives its children, so the dev command and the Sky/Cocoon it starts
	// resolve the same cache keys and defines.
	crate::Build::Driver::CLI::Environment::Publish_Environment::Fn(
		&LandRoot,
		&mut EnvironmentVariables,
	);

	// The Rest tree and the materialized frontend show the same variant icon
	// Tauri uses, including routes that do not start a Tauri child.
	crate::Icon::Workbench::Publish_Environment(
		&LandRoot,
		&EnvironmentVariables,
	)
	.map_err(|Cause| Enum::InvalidConfig(format!("workbench icon: {Cause}")))?;

	// Tauri reads `tauri.conf.json` before the build script runs. Pass the
	// same per-host `--config` override `Build` passes, so a dev route that
	// falls back to the localhost plugin (no `devUrl`) resolves the embedded
	// `frontendDist` and resource map instead of an empty asset map.
	if crate::Run::Lifecycle::Process::Orchestrate::Setup::Tauri_Dev::Fn(
		&Command,
	) {
		// Clear Tauri's additive resource copy destination before the dev child
		// copies the current resource map into `Target/debug/Static`.
		let Removed = crate::Build::Transaction::Mountain::Tauri::Clear_Resource_Destination::Fn(
			&LandRoot,
			true,
		)
		.map_err(Enum::InvalidConfig)?;

		for Each in Removed {
			println!(
				"Cleared stale Tauri resource destination: {}",
				Each.display()
			);
		}

		// Tauri validates `frontendDist` (`Target/frontend`) before Cargo runs
		// Mountain's build script, which skips configuration in dev mode; build
		// the Sky pages and materialize the embedded frontend first, exactly as
		// the build path does.
		crate::Build::Driver::CLI::Environment::Prepare_Embedded_Frontend::Fn(
			&LandRoot,
			&EnvironmentVariables,
			true,
		)
		.map_err(|Cause| {
			Enum::InvalidConfig(format!("prepare embedded frontend: {Cause}"))
		})?;

		let Icons = crate::Build::Driver::CLI::Stage::Icon::Fn(
			&LandRoot,
			&EnvironmentVariables,
		)
		.map_err(|Cause| Enum::InvalidConfig(format!("icon: {Cause}")))?;

		let Override =
			crate::Build::Driver::CLI::Stage::TauriConfigOverride::Fn(
				&EnvironmentVariables,
				Icons.as_ref(),
			)
			.map_err(Enum::InvalidConfig)?;

		Command.push("--config".to_string());

		Command.push(Override);

		// `pnpm tauri dev` reads `--features` from the command line, not the
		// `CargoFeatures` environment variable the build paths publish: forward
		// the resolved set exactly as `Stage::Execute` and
		// `Build::Transaction::Process` do for `pnpm tauri build`, leaving a
		// caller-supplied `--features`/`-f` untouched.
		if let Some(Features) = EnvironmentVariables
			.get("CargoFeatures")
			.map(|Value| Value.trim())
			.filter(|Value| !Value.is_empty())
		{
			if !Command.iter().any(|Item| Item == "--features" || Item == "-f")
			{
				Command.push("--features".to_string());

				Command.push(Features.to_string());
			}
		}
	}

	// The child receives `HOT_RELOAD`, `WATCH` and `LIVE_RELOAD_PORT`; Maintain
	// itself also watches the configuration inputs that shape the child,
	// refreshes the reload signal file when one changes, and restarts the
	// development child on the debounced change generation. When neither
	// switch is enabled no watcher is attached and the child is waited on
	// exactly as before.
	let Reload = match Config.HotReload || Config.Watch {
		true => Some(
			crate::Run::Lifecycle::Process::Orchestrate::Launch::Watcher::Attach(
				&LandRoot,
			)?,
		),

		false => None,
	};

	crate::Run::Lifecycle::Process::Orchestrate::Launch::Execute::Fn(
		&Command,
		&EnvironmentVariables,
		Reload.as_ref().map(|Each| &Each.Generation),
	)
}

use std::{collections::HashMap, process::Stdio};

use Evidential::Record::Word::Enum::Enum as Word;

use crate::{
	Run::{
		Entry::Error::{Enum, Result::Type},
		Lifecycle::Log::{
			Line::{Complete, Start},
			Status::{HotReload, Watch},
		},
		Setup::{
			Argument::Struct as Argument,
			Config::Struct as RunConfig,
			Profile::Model::Entry::Struct as Profile,
		},
		Values::Environment::Merge::{Resolve, Validate},
	},
	Runtime::Report,
};
