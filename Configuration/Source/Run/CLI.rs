//! # Run::CLI: the configuration-driven run
//!
//! ## Contract
//!
//! - `Fn(Argument:&Struct, Subcommand:Option<Verb>) -> Type<()>`: load the
//!   configuration, dispatch a subcommand when one is given, otherwise run
//!   `Argument.Profile`; refuse when neither is given.
//! - `MUST` resolve the environment once through `Dual`, then apply explicit
//!   flag overrides through `Overrides`.
//! - `MUST` merge the Route record's env pairs after `Overrides`, so the route
//!   keys (`LandRoute`, `LandPreset`, `Variant`, `Pack`, `Boot`, `Product`) are
//!   authoritative exactly as they are for `Build`.
//! - `MUST` default `Compiler` to `Rest`, apply the shared featureless-profile
//!   defaults (`NODE_ENV`, `NODE_VERSION`, `Bundle`, `Clean`, `Compile`),
//!   resolve `Build::Decision` and publish its `LandBundle*` pairs, and publish
//!   the `Increment`/`__INCREMENT__`/`__DEV__`/`__TRACK_DISPOSABLES__`/
//!   `__LAND_DEFINES__` environment exactly as `Build` does (mechanism: the
//!   shared `Build::CLI` helpers).
//! - `MUST` accept the union of the shell and build key vocabularies when
//!   `MergeEnvironment` is true, so the dev child receives every variable
//!   `Build` would receive.
//! - `MUST` stop before the child process when `DryRun` is true.
//! - `MUST` build the Sky pages and materialize the embedded frontend
//!   (`Build::CLI::Prepare_Embedded_Frontend`) before `pnpm tauri dev`, so
//!   Tauri's `frontendDist` validation sees the same `Target/frontend` the
//!   build path prepares.
//! - `MUST` pass `--config <override>` to `pnpm tauri dev`, built by
//!   `Build::CLI::TauriConfigOverride`, so the dev child resolves the same
//!   per-host `frontendDist` and resource map as `Build`.
//! - Refuses a missing or unreadable configuration file when
//!   `Configuration::Load::Fn` fails (mechanism: `Result` mapped to
//!   `Enum::Refused`).
//! - Refuses an unknown profile name in `Run`, `Show`, `Validate` and `Resolve`
//!   when `Config.Profiles.get` returns `None` (mechanism: `match` returning
//!   `Enum::Refused`).
//! - `MUST NOT` rename the printed header or the resolved-environment summary;
//!   they are the output contract.
//!
//! ## Limits
//!
//! - Does not write or migrate the configuration file.
//! - `List` omits profiles whose names start with neither `debug` nor
//!   `production`, `release` or `web`.
//!
//! Implementation detail: `Dispatch`, `Run`, `Relevant` and `Execute` are the
//! private steps of the run; `List`, `Show`, `Validate`, `Resolve`, `Header`,
//! `Print`, `Alias`, `Dual` and `Overrides` live in
//! `Configuration::Profile::CLI`.

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

use crate::{
	CLI::Run::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::{
		Command::Stream,
		Error::{Enum, Result::Type},
	},
};

/// Run one configuration-driven development run, or one of its subcommands.
pub fn Fn(Argument:&Struct, Subcommand:Option<Verb>) -> Type<()> {
	let ConfigPath = Argument
		.Config
		.clone()
		.unwrap_or_else(|| PathBuf::from(".vscode/land-config.json"));

	let Config = Configuration::Load::Fn(&ConfigPath).map_err(|Cause| {
		Enum::Refused(format!("Failed to load configuration: {}", Cause))
	})?;

	match &Subcommand {
		Some(Command) => {
			return Dispatch(Argument, Command, &Config);
		},

		None => {},
	}

	match &Argument.Profile {
		Some(Name) => {
			return Run(Argument, Name, &Config, Argument.DryRun);
		},

		None => {},
	}

	Err(Enum::Refused(
		concat!(
			"No command specified. Use --Profile <name> to run or ",
			"--help for usage."
		)
		.to_string(),
	))
}

/// Dispatch one run subcommand.
fn Dispatch(
	Argument:&Struct,

	Command:&Verb,

	Config:&Configuration::Struct,
) -> Type<()> {
	match Command {
		Verb::Run { Profile, HotReload: _HotReload, DryRun } => {
			Run(Argument, Profile, Config, *DryRun)
		},

		Verb::ListProfiles { Verbose } => {
			crate::Configuration::Profile::CLI::List(
				"Land Run System - Available Profiles",
				Config,
				*Verbose,
				" ",
				" ",
				false,
			)
		},

		Verb::ShowProfile { Profile } => {
			crate::Configuration::Profile::CLI::Show(
				Profile, Config, " ", false, false,
			)
		},

		Verb::ValidateProfile { Profile } => {
			crate::Configuration::Profile::CLI::Validate(
				Profile, Config, " ", false,
			)
		},

		Verb::Resolve { Profile, Format: _Format } => {
			crate::Configuration::Profile::CLI::Resolve(
				Profile, Config, " ", false,
			)
		},
	}
}

/// Run one profile.
fn Run(
	Argument:&Struct,

	Name:&str,

	Config:&Configuration::Struct,

	DryRun:bool,
) -> Type<()> {
	// Resolve the profile name, following an alias when the file has one.
	let Resolved = crate::Configuration::Profile::CLI::Alias(Name, Config);

	let Entry = M!(Take_Some_Or(Config.Profiles.get(&Resolved), Found, {
		return Err(Enum::Refused(format!(
			"Profile '{}' not found. Available profiles: {}",
			Resolved,
			Config.Profiles.keys().cloned().collect::<Vec<_>>().join(", ")
		)));
	}));

	// Print the run header.
	crate::Configuration::Profile::CLI::Header("Run", &Resolved, Entry);

	// Resolve the environment with the dual-path merge.
	let mut EnvironmentVariables = crate::Configuration::Profile::CLI::Dual(
		Entry,
		Config,
		Argument.MergeEnvironment,
		&Argument.EnvironmentOverride,
		Relevant,
	);

	// The compiler every profile uses unless a later layer says otherwise, as
	// in `Build`: a profile, a template or `--Env Compiler=...` still wins.
	EnvironmentVariables
		.entry("Compiler".to_string())
		.or_insert_with(|| "Rest".to_string());

	// Apply the explicit flag overrides.
	let mut EnvironmentVariables =
		crate::Configuration::Profile::CLI::Overrides(
			EnvironmentVariables,
			&Argument.Workbench,
			&Argument.NodeVersion,
			&Argument.Environment,
			&Argument.Dependency,
		);

	// The Route record is authoritative for the route keys, as in `Build`:
	// `TauriConfigOverride` selects the host from `LandPreset`/`Variant`/
	// `Product`/`TierSchemeAssets`, so the dev child must receive the same
	// route environment the build does.
	let LandRoot = crate::Runtime::Root::Fn()?;

	let Route = crate::Build::Route::For_Profile(&LandRoot, &Resolved)?;

	if let Some(Row) = &Route {
		for (Key, Value) in crate::Build::Route::Env_Pairs(Row) {
			EnvironmentVariables.insert(Key.to_string(), Value);
		}
	}

	// Route-only profiles (and configured profiles without a feature set) have
	// no profile environment of their own. Give them the same build defaults
	// `Build` supplies, without overriding a profile, template or CLI value.
	crate::Build::CLI::Featureless_Defaults(
		&Resolved,
		Entry.Features.is_some(),
		&mut EnvironmentVariables,
	);

	// Resolve the one Rest–Sky plan row after the Route environment is merged,
	// then publish its LandBundle* pairs for the dev child and Sky, as `Build`
	// does.
	let Decision = crate::Build::Decision::Resolve(
		&Resolved,
		Route.as_ref(),
		&EnvironmentVariables,
	)?;

	for (Key, Value) in crate::Build::Decision::Env_Pairs(&Decision) {
		EnvironmentVariables.insert(Key.to_string(), Value);
	}

	// Print the resolved configuration.
	if Argument.Verbose || DryRun {
		crate::Configuration::Profile::CLI::Print(&EnvironmentVariables, " ");
	}

	// A dry run stops here.
	match DryRun {
		true => {
			println!("\nDry run complete. No changes made.");

			return Ok(());
		},

		false => {},
	}

	// Execute the run.
	Execute(&Resolved, Config, &EnvironmentVariables, &Argument.RunArgs)
}

/// Whether a variable belongs to the run system.
fn Relevant(Key:&str) -> bool {
	crate::Configuration::Profile::CLI::Relevant(
		Key,
		&[
			crate::Run::Environment::Resolve::ShellVariables,
			Common::Environment::Keys::Build,
		],
	)
}

/// Start the development command with the resolved environment.
fn Execute(
	Name:&str,

	_Config:&Configuration::Struct,

	EnvironmentVariables:&HashMap<String, String>,

	RunArgs:&[String],
) -> Type<()> {
	// Whether the profile kind is a debug run.
	let IsDebug = Name.starts_with("debug");

	let SeamCwd = std::env::current_dir().map_err(|Cause| {
		Enum::Refused(format!("No working directory: {}", Cause))
	})?;

	let LandRoot = crate::Runtime::Root::Fn()?;

	// Publish the same provider-owned Increment and define globals `Build`
	// gives its children, so the dev command and the Sky/Cocoon it starts
	// resolve the same cache keys and defines.
	let mut EnvironmentVariables = EnvironmentVariables.clone();

	crate::Build::CLI::Publish_Environment(
		&LandRoot,
		&mut EnvironmentVariables,
	);

	// The command a development run starts.
	let RunCommand = match IsDebug {
		true => "pnpm tauri dev",

		false => "pnpm dev",
	};

	let mut CommandArgs:Vec<String> =
		RunCommand.split_whitespace().map(|Item| Item.to_string()).collect();

	CommandArgs.extend(RunArgs.iter().cloned());

	// Tauri reads `tauri.conf.json` before the build script runs. Pass the
	// same per-host `--config` override `Build` passes, so a dev route that
	// falls back to the localhost plugin (no `devUrl`) resolves the embedded
	// `frontendDist` and resource map instead of an empty asset map.
	if IsDebug {
		// Tauri validates `frontendDist` (`Target/frontend`) before Cargo runs
		// Mountain's build script, which skips configuration in dev mode; build
		// the Sky pages and materialize the embedded frontend first, exactly as
		// the build path does.
		crate::Build::CLI::Prepare_Embedded_Frontend(
			&LandRoot,
			&EnvironmentVariables,
			IsDebug,
		)?;

		let Override =
			crate::Build::CLI::TauriConfigOverride(&EnvironmentVariables)
				.map_err(Enum::Refused)?;

		CommandArgs.push("--config".to_string());

		CommandArgs.push(Override);
	}

	println!("Executing: {}", CommandArgs.join(" "));

	println!("With environment variables:");

	for (Key, Value) in EnvironmentVariables.iter().take(10) {
		println!(" {}={}", Key, Value);
	}

	match EnvironmentVariables.len() > 10 {
		true => {
			println!(" ... and {} more", EnvironmentVariables.len() - 10);
		},

		false => {},
	}

	let (ShellCommand, Args) = CommandArgs
		.split_first()
		.ok_or_else(|| Enum::Refused("Empty command".to_string()))?;

	let SeamArgs:Vec<&str> = Args.iter().map(|Item| Item.as_str()).collect();

	// Pass every resolved variable to the child.
	let mut SeamEnvironment:Vec<(&str, &str)> = EnvironmentVariables
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	// Mark that the environment was merged.
	SeamEnvironment.push(("MAINTAIN_RUN_MODE", "true"));

	let Code = Stream::Fn(
		ShellCommand.as_str(),
		&SeamArgs,
		&SeamCwd,
		&SeamEnvironment,
	)
	.map_err(|Cause| {
		Enum::Command(format!(
			"Failed to execute run command ({}): {}",
			ShellCommand, Cause
		))
	})?;

	match Code == 0 {
		true => {
			println!("\n{}", "Run completed successfully!".green());

			Ok(())
		},

		false => {
			Err(Enum::Command(format!("Run failed with exit code: {}", Code)))
		},
	}
}
