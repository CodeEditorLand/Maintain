//! # Configuration::Profile::CLI: the profile CLI helpers Build and Run share
//!
//! ## Contract
//!
//! - `Alias(Name, Config) -> String`: resolve a profile alias from
//!   `Config.CLI.ProfileAliases`, or return `Name` unchanged.
//! - `Overrides(Environment, Workbench, NodeVersion, EnvironmentName,
//!   Dependency) -> HashMap<String, String>`: apply explicit flag overrides on
//!   top of a resolved environment; a workbench clears the other workbench
//!   flags and `BrowserProxy` before setting the chosen one.
//! - `Dual(Entry, Config, MergeEnvironment, Overrides, Relevant)`: merge the
//!   template, shell, profile and CLI environment layers.
//! - `Header(Verb, Name, Entry)`: print the `Land <Verb>: <Name>` header.
//! - `Print(EnvironmentVariables, Indent)`: print the resolved environment.
//! - `List(Title, Config, Verbose, Indent, Verbose_Indent, Bundlers)`: list the
//!   declared profiles grouped by kind.
//! - `Show(Name, Config, Indent, Workbench_Details, Build_Command)`: show one
//!   profile; `Workbench_Details` prints the workbench feature set and
//!   `Build_Command` prints the build command.
//! - `Validate(Name, Config, Indent, Check_Workbench)`: report profile issues
//!   and warnings; `Check_Workbench` checks the workbench against
//!   `Config.Workbench.Available`.
//! - `Resolve(Name, Config, Indent, Route)`: show one profile's resolved
//!   environment; `Route` prints the Route record row when the profile maps.
//! - `Command(Name, Config) -> String`: the build command a profile kind runs.
//! - `Print_Workbench(Found)`: print one workbench feature set.
//! - `Relevant(Key, Sets) -> bool`: whether `Key` is a workbench flag or a
//!   member of any extra key set.
//! - `MUST` each `Indent` parameter keep the caller's exact output spacing.
//!
//! ## Limits
//!
//! - Does not own the `Relevant` variable predicate; `Build::CLI::Relevant` and
//!   `Run::CLI::Relevant` pass their own.
//! - Does not apply the build-only `Compiler=Rest` default; `Build::CLI` adds
//!   it after `Dual`.
//! - Does not validate the workbench name unless `Check_Workbench` is true.
//!
//! Because: the build and run CLIs each carried their own copy of these
//! presentation and resolution helpers; one owner keeps them from drifting.

use std::collections::HashMap;

use colored::Colorize;

use crate::{
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::Error::{Enum, Result::Type},
};

/// Resolve a profile name, following an alias when the file has one.
pub fn Alias(Name:&str, Config:&Configuration::Struct) -> String {
	match &Config.CLI {
		Some(Settings) => {
			match Settings.ProfileAliases.get(Name) {
				Some(Resolved) => {
					return Resolved.clone();
				},

				None => {},
			}
		},

		None => {},
	}

	Name.to_string()
}

/// Apply the explicit flag overrides to a resolved environment.
pub fn Overrides(
	mut Environment:HashMap<String, String>,

	Workbench:&Option<String>,

	NodeVersion:&Option<String>,

	EnvironmentName:&Option<String>,

	Dependency:&Option<String>,
) -> HashMap<String, String> {
	match Workbench {
		Some(Chosen) => {
			// Clear every workbench flag, then set the chosen one.
			for Name in crate::Run::Environment::Workbench::Names {
				Environment.remove(*Name);
			}

			Environment.remove("BrowserProxy");

			Environment.insert(Chosen.clone(), "true".to_string());
		},

		None => {},
	}

	match NodeVersion {
		Some(Version) => {
			Environment.insert("NODE_VERSION".to_string(), Version.clone());
		},

		None => {},
	}

	match EnvironmentName {
		Some(Value) => {
			Environment.insert("NODE_ENV".to_string(), Value.clone());
		},

		None => {},
	}

	match Dependency {
		Some(Value) => {
			Environment.insert("Dependency".to_string(), Value.clone());
		},

		None => {},
	}

	Environment
}

/// Merge the environment with the dual-path rule.
pub fn Dual(
	Entry:&Profile,

	Config:&Configuration::Struct,

	MergeEnvironment:bool,

	Overrides:&[(String, String)],

	Relevant:fn(&str) -> bool,
) -> HashMap<String, String> {
	let mut Environment = HashMap::new();

	// Layer 1: the template defaults are the lowest priority.
	match &Config.Templates {
		Some(Templates) => {
			for (Key, Value) in &Templates.Environment {
				Environment.insert(Key.clone(), Value.clone());
			}
		},

		None => {},
	}

	// Layer 2: merge the shell environment, when it was asked for.
	match MergeEnvironment {
		true => {
			for (Key, Value) in std::env::vars() {
				match Relevant(&Key) {
					true => {
						Environment.insert(Key, Value);
					},

					false => {},
				}
			}
		},

		false => {},
	}

	// Layer 3: the profile environment overrides the shell.
	match &Entry.Environment {
		Some(ProfileEnvironment) => {
			for (Key, Value) in ProfileEnvironment {
				Environment.insert(Key.clone(), Value.clone());
			}
		},

		None => {},
	}

	// Layer 4: the CLI overrides are the highest priority.
	for (Key, Value) in Overrides {
		Environment.insert(Key.clone(), Value.clone());
	}

	Environment
}

/// Print the header of one build or run.
pub fn Header(Verb:&str, Name:&str, Entry:&Profile) {
	println!("\n========================================");

	println!("Land {Verb}: {Name}");

	println!("========================================");

	match &Entry.Description {
		Some(Description) => {
			println!("Description: {}", Description);
		},

		None => {},
	}

	match &Entry.Workbench {
		Some(Workbench) => {
			println!("Workbench: {}", Workbench);
		},

		None => {},
	}
}

/// Print a resolved environment map.
pub fn Print(EnvironmentVariables:&HashMap<String, String>, Indent:&str) {
	println!("\nResolved Environment:");

	let mut SortedEnvironment:Vec<_> = EnvironmentVariables.iter().collect();

	SortedEnvironment.sort_by_key(|(Key, _)| Key.as_str());

	for (Key, Value) in SortedEnvironment {
		let DisplayValue = match Value.is_empty() {
			true => "(empty)",

			false => Value,
		};

		println!("{Indent}{:<25} = {}", Key, DisplayValue);
	}
}

/// List every profile the configuration declares.
pub fn List(
	Title:&str,

	Config:&Configuration::Struct,

	Verbose:bool,

	Indent:&str,

	Verbose_Indent:&str,

	Bundlers:bool,
) -> Type<()> {
	println!("\n{Title}");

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

	let mut BundlerProfiles:Vec<_> = match Bundlers {
		true => {
			Config
				.Profiles
				.iter()
				.filter(|(Key, _)| {
					Key.contains("bundler")
						|| Key.contains("swc")
						|| Key.contains("oxc")
				})
				.collect()
		},

		false => Vec::new(),
	};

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
			"{Indent}{:<20} - {}{}",
			Name.green(),
			Entry.Description.as_deref().unwrap_or("No description"),
			Marker.bright_magenta()
		);

		if Verbose {
			match &Entry.Workbench {
				Some(Workbench) => {
					println!("{Verbose_Indent}Workbench: {}", Workbench);
				},

				None => {},
			}

			match &Entry.Features {
				Some(Features) => {
					for (Feature, Enabled) in Features {
						let Status = match *Enabled {
							true => "[X]",

							false => "[ ]",
						};

						println!(
							"{Verbose_Indent}{:>20} {} = {}",
							Feature.cyan(),
							Status,
							Enabled
						);
					}
				},

				None => {},
			}
		}
	}

	// Print the release profiles.
	println!("\nRelease Profiles:");

	for (Name, Entry) in &ReleaseProfiles {
		println!(
			"{Indent}{:<20} - {}",
			Name.green(),
			Entry.Description.as_deref().unwrap_or("No description")
		);

		if Verbose {
			match &Entry.Workbench {
				Some(Workbench) => {
					println!("{Verbose_Indent}Workbench: {}", Workbench);
				},

				None => {},
			}
		}
	}

	// Print the bundler profiles.
	match BundlerProfiles.is_empty() {
		true => {},

		false => {
			println!("\nBundler Profiles:");

			for (Name, Entry) in &BundlerProfiles {
				println!(
					"{Indent}{:<20} - {}",
					Name.green(),
					Entry.Description.as_deref().unwrap_or("No description")
				);
			}
		},
	}

	// Print the CLI aliases, when the file declares any.
	match &Config.CLI {
		Some(CLIConfig) => {
			match CLIConfig.ProfileAliases.is_empty() {
				true => {},

				false => {
					println!("\nProfile Aliases:");

					for (AliasName, Target) in &CLIConfig.ProfileAliases {
						println!(
							"{Indent}{:<10} -> {}",
							AliasName.cyan(),
							Target
						);
					}
				},
			}
		},

		None => {},
	}

	println!();

	Ok(())
}

/// Show the details of one profile.
pub fn Show(
	Name:&str,

	Config:&Configuration::Struct,

	Indent:&str,

	Workbench_Details:bool,

	Build_Command:bool,
) -> Type<()> {
	let Resolved = Alias(Name, Config);

	let Entry = M!(Take_Some_Or(Config.Profiles.get(&Resolved), Found, {
		return Err(Enum::Refused(format!(
			"Profile '{}' not found.",
			Resolved
		)));
	}));

	println!("\nProfile:: {}", Resolved.green());

	println!("{}\n", "=".repeat(50));

	// Description.
	match &Entry.Description {
		Some(Description) => {
			println!("Description: {}", Description);
		},

		None => {},
	}

	// Workbench.
	match &Entry.Workbench {
		Some(Workbench) => {
			println!("\nWorkbench:");

			println!("{Indent}Type: {}", Workbench);

			if Workbench_Details {
				match &Config.Workbench {
					Some(WorkbenchConfig) => {
						match &WorkbenchConfig.Features {
							Some(Features) => {
								match Features.get(Workbench) {
									Some(Found) => {
										Print_Workbench(Found);
									},

									None => {},
								}
							},

							None => {},
						}
					},

					None => {},
				}
			}
		},

		None => {},
	}

	// Environment variables.
	println!("\nEnvironment Variables:");

	match &Entry.Environment {
		Some(Environment) => {
			let mut SortedEnvironment:Vec<_> = Environment.iter().collect();

			SortedEnvironment.sort_by_key(|(Key, _)| Key.as_str());

			for (Key, Value) in SortedEnvironment {
				println!("{Indent}{:<25} = {}", Key, Value);
			}
		},

		None => {},
	}

	// Features.
	match &Entry.Features {
		Some(Features) => {
			println!("\nFeatures:");

			println!("\n{Indent}Enabled:");

			let mut SortedFeatures:Vec<_> =
				Features.iter().filter(|(_, Enabled)| **Enabled).collect();

			SortedFeatures.sort_by_key(|(Key, _)| Key.as_str());

			for (Feature, _) in &SortedFeatures {
				println!("{Indent}{:<30}", Feature.green());
			}
		},

		None => {},
	}

	// Build command.
	if Build_Command {
		let BuildCommand = Command(&Resolved, Config);

		println!("\nBuild Command: {}", BuildCommand);
	}

	println!();

	Ok(())
}

/// Print the feature set of one workbench.
pub fn Print_Workbench(
	Found:&crate::Configuration::Workbench::Feature::Struct,
) {
	match &Found.Coverage {
		Some(Coverage) => {
			println!("  Coverage: {}", Coverage);
		},

		None => {},
	}

	match &Found.Complexity {
		Some(Complexity) => {
			println!("  Complexity: {}", Complexity);
		},

		None => {},
	}

	match Found.Polyfills.unwrap_or(false) {
		true => {
			println!("  Polyfills: enabled");
		},

		false => {},
	}

	match Found.MountainProviders.unwrap_or(false) {
		true => {
			println!("  Mountain Providers: enabled");
		},

		false => {},
	}

	match Found.WindServices.unwrap_or(false) {
		true => {
			println!("  Wind Services: enabled");
		},

		false => {},
	}
}

/// Validate one profile's configuration.
pub fn Validate(
	Name:&str,

	Config:&Configuration::Struct,

	Indent:&str,

	Check_Workbench:bool,
) -> Type<()> {
	let Resolved = Alias(Name, Config);

	let Entry = M!(Take_Some_Or(Config.Profiles.get(&Resolved), Found, {
		return Err(Enum::Refused(format!(
			"Profile '{}' not found.",
			Resolved
		)));
	}));

	println!("\nValidating Profile:: {}", Resolved.green());

	println!("{}\n", "=".repeat(50));

	let mut Issues = Vec::new();

	let mut Warnings = Vec::new();

	// Description.
	match Entry.Description.is_none() {
		true => {
			Warnings.push("Profile has no description".to_string());
		},

		false => {},
	}

	// Workbench.
	match &Entry.Workbench {
		Some(Workbench) => {
			if Check_Workbench {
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
									},

									false => {},
								}
							},

							None => {},
						}
					},

					None => {},
				}
			}
		},

		None => {
			Issues.push("Profile has no workbench type specified".to_string());
		},
	}

	// Environment variables.
	match Entry.Environment.as_ref().is_none_or(|Each| Each.is_empty()) {
		true => {
			Warnings.push(
				"Profile has no environment variables defined".to_string(),
			);
		},

		false => {},
	}

	// Display the result.
	match Issues.is_empty() && Warnings.is_empty() {
		true => {
			println!("{}", "Profile is valid!".green());
		},

		false => {
			match Warnings.is_empty() {
				true => {},

				false => {
					println!(
						"\n{} Warnings:",
						Warnings.len().to_string().yellow()
					);

					for Warning in &Warnings {
						println!("{Indent}- {}", Warning.yellow());
					}
				},
			}

			match Issues.is_empty() {
				true => {},

				false => {
					println!("\n{} Issues:", Issues.len().to_string().red());

					for Issue in &Issues {
						println!("{Indent}- {}", Issue.red());
					}
				},
			}
		},
	}

	println!();

	Ok(())
}

/// Show the environment resolution of one profile.
pub fn Resolve(
	Name:&str,

	Config:&Configuration::Struct,

	Indent:&str,

	Route:bool,
) -> Type<()> {
	let Resolved = Alias(Name, Config);

	let Entry = M!(Take_Some_Or(Config.Profiles.get(&Resolved), Found, {
		return Err(Enum::Refused(format!(
			"Profile '{}' not found.",
			Resolved
		)));
	}));

	println!("\nResolved Profile:: {}", Resolved.green());

	println!("{}\n", "=".repeat(50));

	// The Route/Variant row from the single Route record, when the profile
	// maps.
	if Route {
		match crate::Runtime::Root::Fn().ok().and_then(|LandRoot| {
			crate::Build::Route::For_Profile(&LandRoot, &Resolved)
				.ok()
				.flatten()
		}) {
			Some(Row) => {
				println!("Route: {}\n", crate::Build::Route::Summary(&Row))
			},

			None => {},
		}
	}

	// Profile information.
	match &Entry.Description {
		Some(Description) => {
			println!("Description: {}", Description);
		},

		None => {},
	}

	match &Entry.Workbench {
		Some(Workbench) => {
			println!("Workbench: {}", Workbench);
		},

		None => {},
	}

	// Environment variables.
	match &Entry.Environment {
		Some(Environment) => {
			println!("\nEnvironment Variables ({}):", Environment.len());

			for (Key, Value) in Environment {
				println!("{Indent}{} = {}", Key.green(), Value);
			}
		},

		None => {},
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

				println!("{Indent}{} {}", Status, Feature);
			}
		},

		None => {},
	}

	println!();

	Ok(())
}

/// The build command a profile kind runs.
pub fn Command(Name:&str, Config:&Configuration::Struct) -> String {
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
		match Name.starts_with("web") {
			// The browser profile has no Tauri build: its product is the
			// server tree `Rest server` produces.
			true => "Rest server".to_string(),

			false => {
				match Name.starts_with("production") {
					true => "pnpm tauri build".to_string(),

					false => "pnpm tauri build --debug".to_string(),
				}
			},
		}
	};

	match &Config.BuildCommands {
		Some(BuildCommands) => {
			BuildCommands
				.get(CommandKey)
				.cloned()
				.unwrap_or_else(|| Fallback(CommandKey))
		},

		None => Fallback(CommandKey),
	}
}

/// Whether `Key` belongs to the build or run environment: a workbench flag or
/// a member of any extra key set.
pub fn Relevant(Key:&str, Sets:&[&[&str]]) -> bool {
	if crate::Run::Environment::Workbench::Names.contains(&Key) {
		return true;
	}

	Sets.iter().any(|Set| Set.contains(&Key))
}
