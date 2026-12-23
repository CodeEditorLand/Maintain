//! # Run::Process::Orchestrate: the development run itself
//!
//! ## Contract
//!
//! - `Fn(Argument:&Argument) -> Type<()>`: resolve the environment from the
//!   profile and shell with `Argument.Environment` overrides, default
//!   `Compiler` to `Rest`, merge the Route record's env pairs and the shared
//!   featureless defaults, resolve `Build::Decision` and publish its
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
//!   `match` in `Determine`).
//! - `MUST` merge the Route record's env pairs before the command runs, and
//!   append `--config <override>` from `Build::CLI::TauriConfigOverride` when
//!   the command is `pnpm tauri dev`, so the dev child resolves the same
//!   per-host `frontendDist` and resource map as `Build`.
//! - `MUST` build the Sky pages and materialize the embedded frontend
//!   (`Build::CLI::Prepare_Embedded_Frontend`) before `pnpm tauri dev`, and
//!   publish the same `Increment`/define globals
//!   (`Build::CLI::Publish_Environment`) as `Build`.
//! - `MUST` give the child the resolved map plus `MAINTAIN_RUN_MODE=true`,
//!   inherit stdin, stdout and stderr, and return `Err(Enum::ProcessStart)` on
//!   a failed spawn or `Err(Enum::ProcessExit(Code))` on a non-zero exit
//!   (mechanism: `Command::envs`/`.env`, `map_err`, `match Status.success()`).
//!
//! ## Limits
//!
//! - Does not time out or kill the child; it waits for the child to exit.
//! - Does not validate the environment itself; `Run::Environment::Validate`
//!   owns the messages and any message stops the run.
//! - Does not merge the environment itself; `Run::Environment::Resolve` owns
//!   the four layers.
//!
//! Implementation detail: `Header`, `Determine`, `Tauri_Dev` and `Execute` are
//! the private steps `Fn` performs, and `Watcher` is a private placeholder no
//! entry calls.

use std::{collections::HashMap, process::Stdio};

use Evidential::Word;

use crate::{
	Run::{
		Argument::Struct as Argument,
		Config::Struct as RunConfig,
		Environment::{Resolve, Validate},
		Error::{Enum, Result::Type},
		Log::{Complete, HotReload, Start, Watch},
		Profile::Entry::Struct as Profile,
	},
	Runtime::Report,
};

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

	// The compiler every profile uses unless a later layer says otherwise, as
	// in `Build`: a profile, a template or `--Env Compiler=...` still wins.
	EnvironmentVariables
		.entry("Compiler".to_string())
		.or_insert_with(|| "Rest".to_string());

	// The Route record is authoritative for the route keys, as in `Build`:
	// `TauriConfigOverride` selects the host from `LandPreset`/`Variant`/
	// `Product`/`TierSchemeAssets`, so the dev child must receive the same
	// route environment the build does.
	let LandRoot = crate::Runtime::Root::Fn()
		.map_err(|Cause| Enum::InvalidConfig(format!("route: {Cause}")))?;

	let Route = crate::Build::Route::For_Profile(&LandRoot, &Argument.Profile)
		.map_err(|Cause| Enum::InvalidConfig(format!("route: {Cause}")))?;

	if let Some(Row) = &Route {
		for (Key, Value) in crate::Build::Route::Env_Pairs(Row) {
			EnvironmentVariables.insert(Key.to_string(), Value);
		}
	}

	// The standalone run has no profile feature set, so give it the same
	// featureless defaults `Build` supplies without overriding a shell value
	// or `--Env` override.
	crate::Build::CLI::Featureless_Defaults(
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
	let Decision = crate::Build::Decision::Resolve(
		&Argument.Profile,
		Route.as_ref(),
		&EnvironmentVariables,
	)
	.map_err(|Cause| {
		Enum::InvalidConfig(format!("bundle decision: {Cause}"))
	})?;

	for (Key, Value) in crate::Build::Decision::Env_Pairs(&Decision) {
		EnvironmentVariables.insert(Key.to_string(), Value);
	}

	let Config = RunConfig::New(Argument, EnvironmentVariables.clone());

	Header(&Config);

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

	let mut Command = Determine(&Config);

	// Publish the same provider-owned Increment and define globals `Build`
	// gives its children, so the dev command and the Sky/Cocoon it starts
	// resolve the same cache keys and defines.
	crate::Build::CLI::Publish_Environment(
		&LandRoot,
		&mut EnvironmentVariables,
	);

	// Tauri reads `tauri.conf.json` before the build script runs. Pass the
	// same per-host `--config` override `Build` passes, so a dev route that
	// falls back to the localhost plugin (no `devUrl`) resolves the embedded
	// `frontendDist` and resource map instead of an empty asset map.
	if Tauri_Dev(&Command) {
		// Tauri validates `frontendDist` (`Target/frontend`) before Cargo runs
		// Mountain's build script, which skips configuration in dev mode; build
		// the Sky pages and materialize the embedded frontend first, exactly as
		// the build path does.
		crate::Build::CLI::Prepare_Embedded_Frontend(
			&LandRoot,
			&EnvironmentVariables,
			true,
		)
		.map_err(|Cause| {
			Enum::InvalidConfig(format!("prepare embedded frontend: {Cause}"))
		})?;

		let Override =
			crate::Build::CLI::TauriConfigOverride(&EnvironmentVariables)
				.map_err(Enum::InvalidConfig)?;

		Command.push("--config".to_string());

		Command.push(Override);
	}

	Execute(&Command, &EnvironmentVariables)
}

/// Print the header of one run.
fn Header(Config:&RunConfig) {
	Report::Line(Word::Section, &["========================================"]);

	Report::Line(
		Word::Section,
		&[&format!("Land Run: {}", Config.ProfileName)],
	);

	Report::Line(Word::Section, &["========================================"]);

	match Config.Selected() {
		Some(Workbench) => {
			Report::Detail(Word::Note, &[&format!("Workbench: {}", Workbench)]);
		},

		None => {},
	}

	let HotReloadText = match Config.HotReload {
		true => "enabled",

		false => "disabled",
	};

	let WatchText = match Config.Watch {
		true => "enabled",

		false => "disabled",
	};

	Report::Detail(Word::Note, &[&format!("Hot-reload: {}", HotReloadText)]);

	Report::Detail(Word::Note, &[&format!("Watch mode: {}", WatchText)]);
}

/// The command a run executes: the caller's when non-empty, else `pnpm tauri
/// dev` for a debug environment and `pnpm dev` otherwise.
fn Determine(Config:&RunConfig) -> Vec<String> {
	match Config.Command.is_empty() {
		false => Config.Command.clone(),

		true => {
			match Config.IsDebug() {
				true => {
					vec![
						"pnpm".to_string(),
						"tauri".to_string(),
						"dev".to_string(),
					]
				},

				false => vec!["pnpm".to_string(), "dev".to_string()],
			}
		},
	}
}

/// Whether the resolved command starts Tauri's development runner.
fn Tauri_Dev(Command:&[String]) -> bool {
	Command.first().map(String::as_str) == Some("pnpm")
		&& Command.get(1).map(String::as_str) == Some("tauri")
		&& Command.get(2).map(String::as_str) == Some("dev")
}

/// Start the command with the resolved environment and report its exit.
///
/// # Errors
///
/// Returns `Enum::ProcessStart` when the command is empty or cannot be spawned,
/// and `Enum::ProcessExit` with the code when it exits non-zero.
fn Execute(
	Command:&[String],

	EnvironmentVariables:&HashMap<String, String>,
) -> Type<()> {
	let Some((Program, Args)) = Command.split_first() else {
		return Err(Enum::ProcessStart("Empty command".to_string()));
	};

	Start::Fn(&Command.join(" "));

	// Resolve a bare name with the host's executable suffixes (Windows
	// `pnpm.cmd`) and carry the resolved POSIX shell's directory on `PATH`, so
	// the package scripts the dev command starts can find `sh`.
	let Resolved = crate::Runtime::Command::Resolve::Fn(Program);

	let mut Command = std::process::Command::new(&Resolved);

	Command
		.args(Args)
		.stdin(Stdio::inherit())
		.stdout(Stdio::inherit())
		.stderr(Stdio::inherit())
		.envs(EnvironmentVariables.iter())
		.env("MAINTAIN_RUN_MODE", "true");

	if crate::Runtime::Shell::Present() {
		Command.env("PATH", crate::Runtime::Shell::Path(&[]));
	}

	let Status = Command.status().map_err(|Cause| {
		Enum::ProcessStart(format!("Failed to start {}: {}", Resolved, Cause))
	})?;

	match Status.success() {
		true => {
			Complete::Fn(true);

			Ok(())
		},

		false => {
			let Code = Status.code().unwrap_or(-1);

			Complete::Fn(false);

			Err(Enum::ProcessExit(Code))
		},
	}
}

/// Report the directories a hot-reload watcher would watch; no watcher is
/// started.
fn Watcher(
	WatchDirs:&[String],

	_Callback:impl Fn() + Send + 'static,
) -> Type<()> {
	Report::Detail(
		Word::Note,
		&[&format!("Hot-reload watcher would watch: {:?}", WatchDirs)],
	);

	Ok(())
}
