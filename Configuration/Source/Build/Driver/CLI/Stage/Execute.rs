//! # Build::Driver::CLI::Stage::Execute: Start the Maintain binary in legacy mode with the resolved environment.

/// Start the Maintain binary in legacy mode with the resolved environment.
///
/// # Errors
///
/// Returns `Enum::Command` when the current directory or child process cannot
/// be resolved, when the child cannot start, or when the child exits non-zero.
pub(crate) fn Fn(
	Name:&str,

	Config:&Configuration::Struct,

	EnvironmentVariables:&HashMap<String, String>,

	BuildArgs:&[String],
) -> Type<()> {
	let mut EnvironmentVariables = EnvironmentVariables.clone();

	// The command this profile kind runs.
	let BuildCommand =
		crate::Configuration::Profile::CLI::Inspect::Command::Fn(Name, Config);

	// Whether the command is a debug build.
	let IsDebug = BuildCommand.to_lowercase().contains("--debug");

	// The Maintain binary expects `Legacy -- <build command> [args...]`: the
	// passthrough is a verb now, so the legacy path is named before the `--`
	// rather than being the root parser's only reading.
	//
	// The command comes from the profile (`BuildCommands`) or the kind's
	// fallback, never a literal in this orchestrator: a profile that names a
	// non-Tauri command runs that command instead of `pnpm tauri build`.
	let mut CommandArgs:Vec<String> =
		BuildCommand.split_whitespace().map(|Each| Each.to_string()).collect();

	let IsTauri = BuildCommand.contains("tauri");

	let SeamCWD = std::env::current_dir().map_err(|Cause| {
		Enum::Refused(format!("No working directory: {}", Cause))
	})?;

	// Resolve the one plan row again against the merged environment so the
	// bundle step and the Tauri/Sky children use the same mode and variant the
	// Build command published as LandBundle*.
	let Route = crate::Build::Resolution::Route::Profile::For_Profile::Fn(
		&SeamCWD, Name,
	)?;

	let Decision = crate::Build::Contract::Decision::Resolve::Fn(
		Name,
		Route.as_ref(),
		&EnvironmentVariables,
	)?;

	let Release = Decision.Release || !IsDebug;

	let RestBinary =
		Constructive::Requirement::Binary::Fn("Rest", &SeamCWD, Release);

	// The workbench product logo (titlebar `.window-appicon`, welcome and
	// onboarding sheets, and the bundled CSS URLs) is the resolved variant
	// icon, the same art the Tauri set is rendered from. Publish it before the
	// bundle copies the Rest tree and before the frontend materializes
	// `/Static/Application`.
	crate::Icon::Workbench::Publish_Environment(
		&SeamCWD,
		&EnvironmentVariables,
	)
	.map_err(|Cause| Enum::Refused(format!("workbench icon: {Cause}")))?;

	if Decision.Mode == "bundled" {
		let Handoff = crate::Build::Transaction::Bundle::Handoff::Ensure::Fn(
			&SeamCWD,
			&Decision,
			&mut EnvironmentVariables,
			&RestBinary,
			Release,
		)?;

		println!(
			"Bundle: {} mode={} variant={} manifest={}",
			Handoff.Build_ID,
			Handoff.Mode,
			Handoff.Variant,
			Handoff.Manifest.display()
		);
	}

	match IsDebug && IsTauri {
		true => {
			// The profile's build command already carries `--debug` (that is
			// what `IsDebug` reads), so only the bundle set is added here.
			// A debug build is not shipped; the flag is what actually
			// prevents a disk image - which then fails whenever a previous
			// image is still mounted. `app` is the macOS bundle type; Windows
			// bundles `nsis` and Linux `deb`, so the set follows the host.
			let Bundle = match std::env::consts::OS {
				"macos" => "app",

				"windows" => "nsis",

				_ => "deb",
			};

			CommandArgs.push("--bundles".to_string());

			CommandArgs.push(Bundle.to_string());
		},

		false => {},
	}

	CommandArgs.extend(BuildArgs.iter().cloned());

	// The `Legacy` child runs the build command directly, so the resolved
	// Cargo feature set must travel on the command line: Tauri reads
	// `--features`, not the `CargoFeatures` environment variable. The shared
	// policy forwards only for `pnpm tauri build` and leaves a caller-supplied
	// `--features`/`-f` untouched.
	crate::Build::Driver::CLI::Stage::Tauri_Command::Forward_Cargo_Features(
		&mut CommandArgs,
		"build",
		EnvironmentVariables.get("CargoFeatures").map(String::as_str),
	);

	// Tauri reads `tauri.conf.json` before `Build.rs` rewrites it. Pass the
	// effective tier-dependent shape on the command line so the bundler and
	// the build script cannot disagree about the asset layout.
	// `Run::Setup::CLI` passes the same override to `pnpm tauri dev`.
	match IsTauri {
		true => {
			let Icons = crate::Build::Driver::CLI::Stage::Icon::Fn(
				&SeamCWD,
				&EnvironmentVariables,
			)?;

			// R24: a failed override resolution must refuse the build, never
			// silently omit `--config` and let the bundler read a stale
			// `tauri.conf.json` while the build script rewrites it.
			let Override =
				TauriConfigOverride(&EnvironmentVariables, Icons.as_ref())
					.map_err(|Cause| Enum::Refused(Cause))?;

			CommandArgs.push("--config".to_string());

			CommandArgs.push(Override);
		},

		false => {},
	}

	// The Maintain binary expects `Legacy -- <build command> [args...]`: the
	// passthrough is a verb now, so the legacy path is named before the `--`
	// rather than being the root parser's only reading.
	let mut MaintainArgs = vec!["Legacy".to_string(), "--".to_string()];

	MaintainArgs.extend(CommandArgs);

	println!("Executing: {}", MaintainArgs.join(" "));

	println!("With environment variables:");

	for (Key, Value) in EnvironmentVariables.iter().take(10) {
		println!("  {}={}", Key, Value);
	}

	match EnvironmentVariables.len() > 10 {
		true => {
			println!("  ... and {} more", EnvironmentVariables.len() - 10);
		},

		false => {},
	}

	Publish_Environment(&SeamCWD, &mut EnvironmentVariables);

	// The one bounded Cargo job count for the single build child this stage
	// starts: an explicit profile CARGO_BUILD_JOBS wins, otherwise the
	// memory-aware Hosted::Execution::Worker Cargo budget applies. Added after
	// the build decision, bundle handoff and published environment so it never
	// changes the plan identity, receipt or published defines.
	let Cargo_Jobs = Hosted::Execution::Worker::Cargo_Jobs_From(
		EnvironmentVariables.get("CARGO_BUILD_JOBS").map(String::as_str),
	)
	.to_string();

	EnvironmentVariables.insert(String::from("CARGO_BUILD_JOBS"), Cargo_Jobs);

	// Cocoon is not a Sky dependency, so its bootstrap bundle must be
	// produced here before Tauri packages the `Cocoon/` resources. Tauri's
	// own `beforeBuildCommand` is blanked by `TauriConfigOverride` below:
	// Maintain already runs the Sky turbo build once, and a second forced
	// run inside `pnpm tauri build` was pure duplicated work.
	Compile_Cocoon(&SeamCWD, &EnvironmentVariables, !IsDebug)?;

	// Desktop `-reactor` profiles compile the Air sidecar with
	// `ReactorIndexing` before Mountain is built, so the Air binary next to
	// Mountain carries the single-owner `ReactorIndexer`. Base profiles carry
	// no `AirFeatures` and leave Air untouched on its legacy path.
	Compile_Air(&SeamCWD, &EnvironmentVariables, Release)?;

	// The path to the Maintain binary: absolute, profile-ordered.
	let MaintainBinary =
		Constructive::Requirement::Binary::Fn("Maintain", &SeamCWD, !IsDebug);

	// The store binary the Sky build polls and publishes with: the same
	// profile-ordered rule, so the build and its store step cannot disagree.
	let StoreBinary =
		Constructive::Requirement::Binary::Fn("Store", &SeamCWD, !IsDebug);

	let SeamArgs:Vec<&str> =
		MaintainArgs.iter().map(|Item| Item.as_str()).collect();

	// Pass every resolved variable to the child.
	let mut SeamEnvironment:Vec<(&str, &str)> = EnvironmentVariables
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	// Mark that the environment was merged.
	SeamEnvironment.push(("MAINTAIN_CLI_MERGED", "true"));

	// The resolved helper binaries travel with the environment: the child
	// build (and the Sky hook it starts) runs the binary this driver resolved
	// instead of picking one by mtime or hardcoding a debug path.
	SeamEnvironment.push(("MaintainBinary", MaintainBinary.as_str()));

	SeamEnvironment.push(("StoreBinary", StoreBinary.as_str()));

	SeamEnvironment.push(("RestBinary", RestBinary.as_str()));

	// The Tauri child (and the package scripts it starts) needs the resolved
	// POSIX shell's directory on `PATH`; build it with the host separator.
	let SeamPath = match ::Runtime::Shell::Resolve::Present::Fn() {
		true => Some(::Runtime::Shell::Environment::Path::Fn(&[])),

		false => None,
	};

	if let Some(Path) = &SeamPath {
		if !EnvironmentVariables.contains_key("PATH") {
			SeamEnvironment.push(("PATH", Path.as_str()));
		}
	}

	// Tauri validates `frontendDist` (`Target/frontend`) before Cargo runs
	// Mountain's build script, so the private frontend must exist before the
	// Tauri CLI starts. Build the Sky pages first, then materialize the
	// frontend from `Sky/Target` and the Rest tree. `TauriConfigOverride`
	// blanks Tauri's `beforeBuildCommand`, so this is the one Sky build for
	// the profile; Tauri validates and embeds the private copy directly.
	if IsTauri {
		// With `LAND_REACTOR_BUILD=1`, the frontend cache skips the Sky pages
		// build and the materialization when the fingerprint and the recorded
		// outputs still match, and repairs only the materialization when the
		// Sky pages are intact. With the env unset this runs the unchanged
		// stage directly.
		crate::Build::Transaction::Frontend::Run::Fn(
			&SeamCWD,
			&EnvironmentVariables,
			Some(std::path::Path::new(&MaintainBinary)),
			|| {
				println!("\nPreparing Sky pages and embedded frontend...");

				let SkyArgs = [
					"run",
					"prepublishOnly",
					"--filter=@codeeditorland/sky",
					"--force",
				];

				let SkyCode =
					Stream::Fn("pnpm", &SkyArgs, &SeamCWD, &SeamEnvironment)
						.map_err(|Cause| {
							Enum::Command(format!(
								"Failed to build Sky pages: {Cause}"
							))
						})?;

				if SkyCode != 0 {
					return Err(Enum::Command(format!(
						"Sky pages build failed with exit code: {SkyCode}"
					)));
				}

				crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn(
					&SeamCWD,
				)
				.map_err(|Cause| {
					Enum::Refused(format!("frontend preparation: {Cause}"))
				})
			},
			|| {
				crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn(
					&SeamCWD,
				)
				.map_err(|Cause| {
					Enum::Refused(format!("frontend preparation: {Cause}"))
				})
			},
		)?;

		Stage_Sidecar(&SeamCWD, &EnvironmentVariables)?;
	}

	// Tauri copies the resource map into the Cargo target directory
	// (`Target/<tier>/Static/...`) additively and never removes files an
	// earlier build left there; clear that copy destination so a stale
	// `Static/extensions` cannot shadow the tree this build just placed.
	if IsTauri {
		crate::Build::Transaction::Mountain::Tauri::Clear_Resource_Destination::Report(
			&SeamCWD,

			IsDebug,
		)
		.map_err(Enum::Refused)?;
	}

	let Code = Stream::Measured(
		"Maintain.Cargo",

		"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/Execute.rs",

		MaintainBinary.as_str(),

		&SeamArgs,

		&SeamCWD,

		&SeamEnvironment,
	)
	.map_err(|Cause| {
		Enum::Command(format!(
			"Failed to execute Maintain binary ({}): {}",
			MaintainBinary, Cause
		))
	})?;

	match Code == 0 {
		true => {
			println!("\n{}", "Build completed successfully!".green());

			Ok(())
		},

		false => {
			Err(Enum::Command(format!("Build failed with exit code: {}", Code)))
		},
	}
}

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Build::Driver::CLI::{
		Compile::{
			Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources,
			Compile_Air::Fn as Compile_Air,
			Compile_Cocoon::Fn as Compile_Cocoon,
			Compile_Wind::Fn as Compile_Wind,
			Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest,
			Wind_IPC_Digest::Fn as Wind_IPC_Digest,
		},
		Environment::{
			Featureless_Defaults::Fn as Featureless_Defaults,
			Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend,
			Publish_Environment::Fn as Publish_Environment,
			Relevant::Fn as Relevant,
			Web::Fn as Web,
		},
		Producer::Rest_Producer::Struct as Rest_Producer,
		Resolve::{
			Build::Fn as Build,
			Dispatch::Fn as Dispatch,
			Route_Profiles::Fn as Route_Profiles,
			Route_Show::Fn as Route_Show,
			VariantBuild::Fn as VariantBuild,
		},
		Size::{Dir_Bytes::Fn as Dir_Bytes, Size::Fn as Size},
		Stage::{
			Prepare::Fn as Prepare,
			Server::Fn as Server,
			Stage_Sidecar::Fn as Stage_Sidecar,
			TauriConfigOverride::Fn as TauriConfigOverride,
		},
	},
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
};
use ::Runtime::Command::Stream;
use self::Fn as Execute;
