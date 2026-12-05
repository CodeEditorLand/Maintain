
//! # Build::CLI::Run: the configuration-driven build
//!
//! ## What this is
//!
//! The one driver of `Maintain Build`: it loads the configuration, then
//! dispatches to the five subcommands, resolves a profile's environment,
//! prints what a dry run would do, and starts the Maintain binary in legacy
//! mode with that environment.
//!
//! ## Why it exists
//!
//! A profile is a named set of build decisions, and the driver is what turns
//! those decisions into one child process. Keeping the whole path in one
//! file means the printed header, the merged environment and the command
//! that runs cannot disagree about what was resolved.
//!
//! ## What it refuses
//!
//! - A second resolution: the environment is merged once, then applied.
//! - A build that ignores `--DryRun`: a dry run stops before the child.
//! - A renamed printed line: the header and the summary are the contract.
//!
//! Implementation detail: `Dispatch`, `Build`, `List`, `Show`, `Validate`,
//! `Resolve`, `Header`, `Print`, `Alias`, `Command`, `Dual`, `Relevant`,
//! `Overrides`, `Execute` and `Binary` are the private steps `Fn` performs,
//! and no other definition calls them.

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

use crate::CLI::Build::Struct;
use crate::CLI::Build::Verb::Enum as Verb;
use crate::Configuration;
use crate::Configuration::Profile::Struct as Profile;
use crate::Runtime::Command::Stream;
use crate::Runtime::Error::{Enum, Result::Type};

/// Run one configuration-driven build, or one of its subcommands.
pub fn Fn(Argument:&Struct, Subcommand:Option<Verb>) -> Type<()> {
	let ConfigPath = Argument
		.Config
		.clone()
		.unwrap_or_else(|| PathBuf::from(".vscode/land-config.json"));

	let Config = Configuration::Load::Fn(&ConfigPath).map_err(|Cause| {
		Enum::Refused(format!(
			"Failed to load configuration: {}",
			Cause
		))
	})?;

	match &Subcommand {
		Some(Command) => {
			return Dispatch(Argument, Command, &Config);
		}

		None => {}
	}

	match &Argument.Profile {
		Some(Name) => {
			return Build(Argument, Name, &Config, Argument.DryRun);
		}

		None => {}
	}

	Err(Enum::Refused(
		concat!(
			"No command specified. Use --Profile <name> to build or ",
			"--help for usage."
		)
		.to_string(),
	))
}

/// Dispatch one build subcommand.
fn Dispatch(
	Argument:&Struct,
	Command:&Verb,
	Config:&Configuration::Struct,
) -> Type<()> {
	match Command {
		Verb::Build { Profile, DryRun } => {
			Build(Argument, Profile, Config, *DryRun)
		}

		Verb::ListProfiles { Verbose } => List(Config, *Verbose),

		Verb::ShowProfile { Profile } => Show(Profile, Config),

		Verb::ValidateProfile { Profile } => Validate(Profile, Config),

		Verb::Resolve { Profile, Format } => {
			Resolve(Profile, Config, Some(Format.to_string()))
		},
	}
}

/// Build one profile.
fn Build(
	Argument:&Struct,
	Name:&str,
	Config:&Configuration::Struct,
	DryRun:bool,
) -> Type<()> {
	// Resolve the profile name, following an alias when the file has one.
	let Resolved = Alias(Name, Config);

	let Entry = match Config.Profiles.get(&Resolved) {
		Some(Found) => Found,

		None => {
			return Err(Enum::Refused(format!(
				"Profile '{}' not found. Available profiles: {}",
				Resolved,
				Config
					.Profiles
					.keys()
					.cloned()
					.collect::<Vec<_>>()
					.join(", ")
			)));
		},
	};

	// Print the build header.
	Header(&Resolved, Entry);

	// Resolve the environment with the dual-path merge.
	let EnvVars =
		Dual(Entry, Config, Argument.MergeEnv, &Argument.Env);

	// Apply the explicit flag overrides.
	let EnvVars = Overrides(
		EnvVars,
		&Argument.Workbench,
		&Argument.NodeVersion,
		&Argument.Environment,
		&Argument.Dependency,
	);

	// Print the resolved configuration.
	if Argument.Verbose || DryRun {
		Print(&EnvVars);
	}

	// A dry run stops here.
	match DryRun {
		true => {
			println!("\n{}", "Dry run complete. No changes made.");

			return Ok(());
		}

		false => {}
	}

	// Execute the build.
	Execute(&Resolved, Config, &EnvVars, &Argument.BuildArgs)
}

/// List every profile the configuration declares.
fn List(Config:&Configuration::Struct, Verbose:bool) -> Type<()> {
	println!("\n{}", "Land Build System - Available Profiles");

	println!("{}\n", "=".repeat(50));

	// Group the profiles by kind.
	let mut DebugProfiles:Vec<_> = Config
		.Profiles
		.iter()
		.filter(|(Key, _)| Key.starts_with("debug"))
		.collect();

	let mut ReleaseProfiles:Vec<_> = Config
		.Profiles
		.iter()
		.filter(|(Key, _)| {
			Key.starts_with("production")
				|| Key.starts_with("release")
				|| Key.starts_with("web")
		})
		.collect();

	let mut BundlerProfiles:Vec<_> = Config
		.Profiles
		.iter()
		.filter(|(Key, _)| {
			Key.contains("bundler") || Key.contains("swc") || Key.contains("oxc")
		})
		.collect();

	DebugProfiles.sort_by_key(|(Key, _)| Key.as_str());

	ReleaseProfiles.sort_by_key(|(Key, _)| Key.as_str());

	BundlerProfiles.sort_by_key(|(Key, _)| Key.as_str());

	// Print the debug profiles.
	println!("{}:", "Debug Profiles".yellow());

	println!();

	for (Name, Entry) in &DebugProfiles {
		let DefaultProfile = Config
			.CLI
			.as_ref()
			.and_then(|Settings| Settings.DefaultProfile.as_ref())
			.map(|Text| Text.as_str())
			.unwrap_or("");

		let Recommended = DefaultProfile == Name.as_str();

		let Marker = match Recommended {
			true => " [RECOMMENDED]",

			false => "",
		};

		println!(
			"  {:<20} - {}{}",
			Name.green(),
			Entry
				.Description
				.as_ref()
				.map(|Text| Text.as_str())
				.unwrap_or("No description"),
			Marker.bright_magenta()
		);

		if Verbose {
			match &Entry.Workbench {
				Some(Workbench) => {
					println!("    Workbench: {}", Workbench);
				}

				None => {}
			}

			match &Entry.Features {
				Some(Features) => {
					for (Feature, Enabled) in Features {
						let Status = match *Enabled {
							true => "[X]",

							false => "[ ]",
						};

						println!(
							"    {:>20} {} = {}",
							Feature.cyan(),
							Status,
							Enabled
						);
					}
				}

				None => {}
			}
		}
	}

	// Print the release profiles.
	println!("\n{}:", "Release Profiles");

	for (Name, Entry) in &ReleaseProfiles {
		println!(
			"  {:<20} - {}",
			Name.green(),
			Entry
				.Description
				.as_ref()
				.map(|Text| Text.as_str())
				.unwrap_or("No description")
		);

		if Verbose {
			match &Entry.Workbench {
				Some(Workbench) => {
					println!("    Workbench: {}", Workbench);
				}

				None => {}
			}
		}
	}

	// Print the bundler profiles.
	match BundlerProfiles.is_empty() {
		true => {}

		false => {
			println!("\n{}:", "Bundler Profiles");

			for (Name, Entry) in &BundlerProfiles {
				println!(
					"  {:<20} - {}",
					Name.green(),
					Entry
						.Description
						.as_ref()
						.map(|Text| Text.as_str())
						.unwrap_or("No description")
				);
			}
		},
	}

	// Print the CLI aliases, when the file declares any.
	match &Config.CLI {
		Some(CliConfig) => {
			match CliConfig.ProfileAliases.is_empty() {
				true => {}

				false => {
					println!("\n{}:", "Profile Aliases");

					for (AliasName, Target) in
						&CliConfig.ProfileAliases
					{
						println!(
							"  {:<10} -> {}",
							AliasName.cyan(),
							Target
						);
					}
				},
			}
		}

		None => {}
	}

	println!();

	Ok(())
}

/// Show the details of one profile.
fn Show(Name:&str, Config:&Configuration::Struct) -> Type<()> {
	let Resolved = Alias(Name, Config);

	let Entry = match Config.Profiles.get(&Resolved) {
		Some(Found) => Found,

		None => {
			return Err(Enum::Refused(format!(
				"Profile '{}' not found.",
				Resolved
			)));
		},
	};

	println!("\n{}: {}", "Profile:", Resolved.green());

	println!("{}\n", "=".repeat(50));

	// Description.
	match &Entry.Description {
		Some(Description) => {
			println!("Description: {}", Description);
		}

		None => {}
	}

	// Workbench.
	match &Entry.Workbench {
		Some(Workbench) => {
			println!("\nWorkbench:");

			println!("  Type: {}", Workbench);

			match &Config.Workbench {
				Some(WorkbenchConfig) => {
					match &WorkbenchConfig.Features {
						Some(Features) => {
							match Features.get(Workbench) {
								Some(Found) => {
									PrintWorkbench(Found);
								}

								None => {}
							}
						}

						None => {}
					}
				}

				None => {}
			}
		}

		None => {}
	}

	// Environment variables.
	println!("\nEnvironment Variables:");

	match &Entry.Env {
		Some(Env) => {
			let mut SortedEnv:Vec<_> = Env.iter().collect();

			SortedEnv.sort_by_key(|(Key, _)| Key.as_str());

			for (Key, Value) in SortedEnv {
				println!("  {:<25} = {}", Key, Value);
			}
		}

		None => {}
	}

	// Features.
	match &Entry.Features {
		Some(Features) => {
			println!("\nFeatures:");

			println!("\n  Enabled:");

			let mut SortedFeatures:Vec<_> =
				Features.iter().filter(|(_, Enabled)| **Enabled).collect();

			SortedFeatures.sort_by_key(|(Key, _)| Key.as_str());

			for (Feature, _) in &SortedFeatures {
				println!("  {:<30}", Feature.green());
			}
		}

		None => {}
	}

	// Build command.
	let BuildCommand = Command(&Resolved, Config);

	println!("\nBuild Command: {}", BuildCommand);

	// Rhai script.
	match &Entry.RhaiScript {
		Some(Script) => {
			println!("\nRhai Script: {}", Script);
		}

		None => {}
	}

	println!();

	Ok(())
}

/// Print the feature set of one workbench.
fn PrintWorkbench(Found:&crate::Configuration::Workbench::Features::Struct) {
	match &Found.Coverage {
		Some(Coverage) => {
			println!("  Coverage: {}", Coverage);
		}

		None => {}
	}

	match &Found.Complexity {
		Some(Complexity) => {
			println!("  Complexity: {}", Complexity);
		}

		None => {}
	}

	match Found.Polyfills.unwrap_or(false) {
		true => {
			println!("  Polyfills: enabled");
		}

		false => {}
	}

	match Found.MountainProviders.unwrap_or(false) {
		true => {
			println!("  Mountain Providers: enabled");
		}

		false => {}
	}

	match Found.WindServices.unwrap_or(false) {
		true => {
			println!("  Wind Services: enabled");
		}

		false => {}
	}
}

/// Validate one profile's configuration.
fn Validate(Name:&str, Config:&Configuration::Struct) -> Type<()> {
	let Resolved = Alias(Name, Config);

	let Entry = match Config.Profiles.get(&Resolved) {
		Some(Found) => Found,

		None => {
			return Err(Enum::Refused(format!(
				"Profile '{}' not found.",
				Resolved
			)));
		},
	};

	println!("\n{}: {}", "Validating Profile:", Resolved.green());

	println!("{}\n", "=".repeat(50));

	let mut Issues = Vec::new();

	let mut Warnings = Vec::new();

	// Description.
	match Entry.Description.is_none() {
		true => {
			Warnings.push("Profile has no description".to_string());
		}

		false => {}
	}

	// Workbench.
	match &Entry.Workbench {
		Some(Workbench) => {
			match &Config.Workbench {
				Some(WorkbenchConfig) => {
					match &WorkbenchConfig.Available {
						Some(Available) => {
							match !Available.contains(Workbench) {
								true => {
									Issues.push(format!(
										concat!(
											"Workbench '{}' not ",
											"defined in workbench ",
											"configuration"
										),
										Workbench
									));
								}

								false => {}
							}
						}

						None => {}
					}
				}

				None => {}
			}
		}

		None => {
			Issues.push(
				"Profile has no workbench type specified".to_string(),
			);
		},
	}

	// Environment variables.
	match Entry.Env.is_none() || Entry.Env.as_ref().unwrap().is_empty() {
		true => {
			Warnings.push(
				"Profile has no environment variables defined".to_string(),
			);
		}

		false => {}
	}

	// Display the result.
	match Issues.is_empty() && Warnings.is_empty() {
		true => {
			println!("{}", "Profile is valid!".green());
		}

		false => {
			match Warnings.is_empty() {
				true => {}

				false => {
					println!(
						"\n{} Warnings:",
						Warnings.len().to_string().yellow()
					);

					for Warning in &Warnings {
						println!("  - {}", Warning.yellow());
					}
				},
			}

			match Issues.is_empty() {
				true => {}

				false => {
					println!(
						"\n{} Issues:",
						Issues.len().to_string().red()
					);

					for Issue in &Issues {
						println!("  - {}", Issue.red());
					}
				},
			}
		},
	}

	println!();

	Ok(())
}

/// Show the environment resolution of one profile.
fn Resolve(
	Name:&str,
	Config:&Configuration::Struct,
	_Format:Option<String>,
) -> Type<()> {
	let Resolved = Alias(Name, Config);

	let Entry = match Config.Profiles.get(&Resolved) {
		Some(Found) => Found,

		None => {
			return Err(Enum::Refused(format!(
				"Profile '{}' not found.",
				Resolved
			)));
		},
	};

	println!("\n{}: {}", "Resolved Profile:", Resolved.green());

	println!("{}\n", "=".repeat(50));

	// Profile information.
	match &Entry.Description {
		Some(Description) => {
			println!("Description: {}", Description);
		}

		None => {}
	}

	match &Entry.Workbench {
		Some(Workbench) => {
			println!("Workbench: {}", Workbench);
		}

		None => {}
	}

	// Environment variables.
	match &Entry.Env {
		Some(Env) => {
			println!("\nEnvironment Variables ({}):", Env.len());

			for (Key, Value) in Env {
				println!("  {} = {}", Key.green(), Value);
			}
		}

		None => {}
	}

	// Features.
	match &Entry.Features {
		Some(Features) => {
			println!("\nFeatures ({}):", Features.len());

			for (Feature, Enabled) in Features {
				let Status = match *Enabled {
					true => "[X]",

					false => "[ ]",
				};

				println!("  {} {}", Status, Feature);
			}
		}

		None => {}
	}

	println!();

	Ok(())
}

/// Print the header of one build.
fn Header(Name:&str, Entry:&Profile) {
	println!("\n{}", "========================================");

	println!("Land Build: {}", Name);

	println!("========================================");

	match &Entry.Description {
		Some(Description) => {
			println!("Description: {}", Description);
		}

		None => {}
	}

	match &Entry.Workbench {
		Some(Workbench) => {
			println!("Workbench: {}", Workbench);
		}

		None => {}
	}
}

/// Print a resolved environment map.
fn Print(EnvVars:&HashMap<String, String>) {
	println!("\nResolved Environment:");

	let mut SortedEnv:Vec<_> = EnvVars.iter().collect();

	SortedEnv.sort_by_key(|(Key, _)| Key.as_str());

	for (Key, Value) in SortedEnv {
		let DisplayValue = match Value.is_empty() {
			true => "(empty)",

			false => Value,
		};

		println!("  {:<25} = {}", Key, DisplayValue);
	}
}

/// Resolve a profile name, following an alias when the file has one.
fn Alias(Name:&str, Config:&Configuration::Struct) -> String {
	match &Config.CLI {
		Some(CliConfig) => {
			match CliConfig.ProfileAliases.get(Name) {
				Some(Resolved) => {
					return Resolved.clone();
				}

				None => {}
			}
		}

		None => {}
	}

	Name.to_string()
}

/// The build command a profile kind runs.
fn Command(Name:&str, Config:&Configuration::Struct) -> String {
	// Determine the command from the profile kind.
	let CommandKey = if Name.starts_with("production")
		|| Name.starts_with("release")
		|| Name.starts_with("web")
	{
		"production"
	} else {
		Name.split('-').next().unwrap_or("debug")
	};

	let Fallback = |_Key:&str| -> String {
		match Name.starts_with("production") {
			true => "pnpm tauri build".to_string(),

			false => "pnpm tauri build --debug".to_string(),
		}
	};

	match &Config.BuildCommands {
		Some(BuildCommands) => {
			BuildCommands
				.get(CommandKey)
				.cloned()
				.unwrap_or_else(|| Fallback(CommandKey))
		}

		None => Fallback(CommandKey),
	}
}

/// Merge the environment with the dual-path rule.
fn Dual(
	Entry:&Profile,
	Config:&Configuration::Struct,
	MergeEnv:bool,
	Overrides:&[(String, String)],
) -> HashMap<String, String> {
	let mut Env = HashMap::new();

	// Layer 1: the template defaults are the lowest priority.
	match &Config.Templates {
		Some(Templates) => {
			for (Key, Value) in &Templates.Env {
				Env.insert(Key.clone(), Value.clone());
			}
		}

		None => {}
	}

	// Layer 2: merge the shell environment, when it was asked for.
	match MergeEnv {
		true => {
			for (Key, Value) in std::env::vars() {
				match Relevant(&Key) {
					true => {
						Env.insert(Key, Value);
					}

					false => {}
				}
			}
		}

		false => {}
	}

	// Layer 3: the profile environment overrides the shell.
	match &Entry.Env {
		Some(ProfileEnv) => {
			for (Key, Value) in ProfileEnv {
				Env.insert(Key.clone(), Value.clone());
			}
		}

		None => {}
	}

	// Layer 4: the CLI overrides are the highest priority.
	for (Key, Value) in Overrides {
		Env.insert(Key.clone(), Value.clone());
	}

	Env
}

/// Whether a variable belongs to the build system.
fn Relevant(Key:&str) -> bool {
	matches!(
		Key,
		"Browser"
			| "Bundle"
			| "CargoFeatures"
			| "Clean"
			| "CocoonEsbuildDefine"
			| "Compile"
			| "Debug"
			| "Dependency"
			| "Mountain"
			| "Wind"
			| "Electron"
			| "BrowserProxy"
			| "NODE_ENV"
			| "NODE_VERSION"
			| "NODE_OPTIONS"
			| "RUST_LOG"
			| "AIR_LOG_JSON"
			| "AIR_LOG_FILE"
			| "Level"
			| "Name"
			| "Prefix"
	)
}

/// Apply the explicit flag overrides to a resolved environment.
fn Overrides(
	mut Env:HashMap<String, String>,
	Workbench:&Option<String>,
	NodeVersion:&Option<String>,
	Environment:&Option<String>,
	Dependency:&Option<String>,
) -> HashMap<String, String> {
	match Workbench {
		Some(Chosen) => {
			// Clear every workbench flag, then set the chosen one.
			Env.remove("Browser");

			Env.remove("Wind");

			Env.remove("Mountain");

			Env.remove("Electron");

			Env.remove("BrowserProxy");

			Env.insert(Chosen.clone(), "true".to_string());
		}

		None => {}
	}

	match NodeVersion {
		Some(Version) => {
			Env.insert("NODE_VERSION".to_string(), Version.clone());
		}

		None => {}
	}

	match Environment {
		Some(Value) => {
			Env.insert("NODE_ENV".to_string(), Value.clone());
		}

		None => {}
	}

	match Dependency {
		Some(Value) => {
			Env.insert("Dependency".to_string(), Value.clone());
		}

		None => {}
	}

	Env
}

/// Start the Maintain binary in legacy mode with the resolved environment.
fn Execute(
	Name:&str,
	Config:&Configuration::Struct,
	EnvVars:&HashMap<String, String>,
	BuildArgs:&[String],
) -> Type<()> {
	// The command this profile kind runs.
	let BuildCommand = Command(Name, Config);

	// Whether the command is a debug build.
	let IsDebug = BuildCommand.to_lowercase().contains("--debug");

	// The Maintain binary expects `-- <build command> [args...]`.
	let mut MaintainArgs = vec!["--".to_string()];

	MaintainArgs.push("pnpm".to_string());

	MaintainArgs.push("tauri".to_string());

	MaintainArgs.push("build".to_string());

	match IsDebug {
		true => {
			MaintainArgs.push("--debug".to_string());
		}

		false => {}
	}

	MaintainArgs.extend(BuildArgs.iter().cloned());

	println!("Executing: {}", MaintainArgs.join(" "));

	println!("With environment variables:");

	for (Key, Value) in EnvVars.iter().take(10) {
		println!("  {}={}", Key, Value);
	}

	match EnvVars.len() > 10 {
		true => {
			println!("  ... and {} more", EnvVars.len() - 10);
		}

		false => {}
	}

	// The path to the Maintain binary.
	let MaintainBinary = Binary();

	let SeamArgs:Vec<&str> =
		MaintainArgs.iter().map(|Item| Item.as_str()).collect();

	// Pass every resolved variable to the child.
	let mut SeamEnvironment:Vec<(&str, &str)> = EnvVars
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	// Mark that the environment was merged.
	SeamEnvironment.push(("MAINTAIN_CLI_MERGED", "true"));

	let SeamCwd = std::env::current_dir()
		.map_err(|Cause| Enum::Refused(format!("No working directory: {}", Cause)))?;

	let Code = Stream::Fn(
		MaintainBinary.as_str(),
		&SeamArgs,
		&SeamCwd,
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
		}

		false => Err(Enum::Command(format!(
			"Build failed with exit code: {}",
			Code
		))),
	}
}

/// The path of the Maintain binary to run.
fn Binary() -> String {
	use std::path::Path;

	// A release build first.
	let ReleasePath = "./Target/release/Maintain";

	match Path::new(ReleasePath).exists() {
		true => {
			return ReleasePath.to_string();
		}

		false => {}
	}

	// Then a debug build.
	let DebugPath = "./Target/debug/Maintain";

	match Path::new(DebugPath).exists() {
		true => {
			return DebugPath.to_string();
		}

		false => {}
	}

	// Then whatever is on the path.
	"maintain".to_string()
}
