//! # Build::CLI: the configuration-driven build
//!
//! ## Contract
//!
//! - `Fn(&Struct, Option<Verb>) -> Type<()>`: loads the optional configuration
//!   (default `.vscode/land-config.json`; an absent file uses an empty root so
//!   Route-record profiles still resolve), takes the per-store build lock
//!   (`Build::Lock`, `Target/Build.lock`) for a real build (not a dry
//!   run or a subcommand), dispatches a subcommand or builds the named profile,
//!   merges the profile environment, resolves the constraint and selection when
//!   the profile declares features, and starts the legacy child build.
//! - `Execute(&str, &Configuration::Struct, &HashMap<String, String>,
//!   &[String]) -> Type<()>`: starts the `Maintain` binary with `Legacy --
//!   <command>` and the resolved environment.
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
//!   when the store exists (mechanism: `Result` from `Store::Junction::Close`);
//!   without a store the producer runs directly.
//!
//! ## Limits
//!
//! - Does not implement the Tauri or Rest build; it resolves a profile and
//!   invokes the child binaries.
//! - Does not write the constraint or selection when `Target/Knowledge.redb` is
//!   absent.
//! - Does not honour a non-default `Resolve` format; the format argument is
//!   ignored and the printed resolution is fixed.
//!
//! Implementation detail: `Dispatch`, `Build`, `List`, `Show`, `Validate`,
//! `Resolve`, `Header`, `Print`, `Alias`, `Command`, `Dual`, `Relevant`,
//! `Overrides`, `Web`, `Server`, `Prepare`, `TauriConfigOverride` and
//! `Rest_Producer` are the private steps `Fn` and `Execute` use; `Execute` is
//! `pub(crate)` and is also called by `Build::Export`.

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

use crate::{
	CLI::Build::{Enum as Verb, Struct},
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::{
		Command::Stream,
		Error::{Enum, Result::Type},
	},
};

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
			let LandRoot = crate::Runtime::Root::Fn()?;

			Some(crate::Build::Lock::Fn(&LandRoot)?)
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

/// Build one shell variant through the single-name resolution path.
fn VariantBuild(Argument:&Struct, Config:&Configuration::Struct) -> Type<()> {
	let LandRoot = crate::Runtime::Root::Fn()?;

	let Requested = Argument
		.Variant
		.as_deref()
		.or(Argument.Flavor.as_deref())
		.unwrap_or("Mountain");

	let Shell = match crate::Build::Variant::Resolve(
		&LandRoot,
		Some(Requested),
		Argument.Flavor.as_deref(),
		Argument.Profile.as_deref(),
	) {
		Ok(Resolution) => Resolution,

		Err(Enum::Refused(Cause)) => {
			return Err(Enum::Refused(Cause));
		},

		Err(Cause) => return Err(Cause),
	};

	let ProfileName = Argument.Profile.clone().unwrap_or_else(|| {
		crate::Build::Variant::Default_Profile(&Shell.Variant)
	});

	crate::Build::Variant::Print(&Shell);

	if Argument.DryRun {
		println!("\nDry run complete. No changes made.");

		return Ok(());
	}

	let mut Effective = Argument.clone();

	Effective.Profile = Some(ProfileName.clone());

	for (Key, Value) in &Shell.Environment {
		Effective.EnvironmentOverride.push((Key.clone(), Value.clone()));
	}

	Build(&Effective, &ProfileName, Config, false)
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
		},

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

	// Map the profile onto the single Route record
	// (`Element/Mountain/.../Route.rs`): every configured profile and every
	// route profile resolves to a Route/Variant row
	// (LandRoute/Variant/Pack/Boot/Product). A route profile not declared in
	// `land-config.json` is synthesised from its row.
	let LandRoot = crate::Runtime::Root::Fn()?;

	let Route = crate::Build::Route::For_Profile(&LandRoot, &Resolved)?;

	let Entry:Profile = match (Config.Profiles.get(&Resolved).cloned(), &Route)
	{
		(Some(Found), _) => Found,

		(None, Some(Row)) => {
			let mut Environment:HashMap<String, String> = HashMap::new();

			for (Key, Value) in crate::Build::Route::Env_Pairs(Row) {
				Environment.insert(Key.to_string(), Value);
			}

			Profile {
				Description:Some(format!(
					"Route profile for preset {} (single Route record)",
					Row.Preset
				)),

				Workbench:Some(Row.Variant.clone()),

				Environment:Some(Environment),

				Features:None,
			}
		},

		(None, None) => {
			return Err(Enum::Refused(format!(
				"Profile '{}' not found. Available profiles: {}; route profiles: {}",
				Resolved,
				Config.Profiles.keys().cloned().collect::<Vec<_>>().join(", "),
				match crate::Build::Route::All_Profiles(&LandRoot) {
					Ok(Rows) =>
						Rows.iter()
							.map(|Each| Each.Profile.clone())
							.collect::<Vec<_>>()
							.join(", "),

					Err(_) => String::new(),
				}
			)));
		},
	};

	// Print the build header and the Route row.
	Header(&Resolved, &Entry);

	if let Some(Row) = &Route {
		println!("Route: {}", crate::Build::Route::Summary(Row));
	}

	// Resolve the environment with the dual-path merge.
	let EnvironmentVariables = Dual(
		&Entry,
		Config,
		Argument.MergeEnvironment,
		&Argument.EnvironmentOverride,
	);

	// Apply the explicit flag overrides.
	let mut EnvironmentVariables = Overrides(
		EnvironmentVariables,
		&Argument.Workbench,
		&Argument.NodeVersion,
		&Argument.Environment,
		&Argument.Dependency,
	);

	// The Route record is authoritative for the route keys; profile env keeps
	// its own keys (Bundle/Clean/Compile/tiers).
	if let Some(Row) = &Route {
		for (Key, Value) in crate::Build::Route::Env_Pairs(Row) {
			EnvironmentVariables.insert(Key.to_string(), Value);
		}
	}

	// Resolve the constraints the profile asks for when it declares features.
	// The workbench names the host and the flags decide the constraints; a
	// profile without features has no host, so no desired row is resolved.
	let Workbench = M!(Entry.Workbench.clone() |> Default);

	let mut Pairs:Vec<(String, bool)> = M!(Entry
		.Features
		.as_ref()
		.map(|Each| {
			Each.iter().map(|(Key, Value)| (Key.clone(), *Value)).collect()
		})
		|> Default);

	Pairs.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	let Wanted = match &Entry.Features {
		Some(_) => {
			match Store::Constraint::From(&Workbench, &Pairs) {
				Ok(Row) => Some(Row),

				// Known Store gap (Electron has no destination yet): keep the
				// profile and its Route row, report the gap, and let the build
				// take the legacy path instead of refusing the whole profile.
				Err(Cause) if Cause.contains("has no destination yet") => {
					println!(
						"constraint gap: {Cause} (Route row still resolved)"
					);

					None
				},

				Err(Cause) => {
					return Err(Enum::Refused(format!(
						"profile {Resolved}: {Cause}"
					)));
				},
			}
		},

		None => None,
	};

	// A dry run prints the constraints and the selection they derive, and
	// never writes the store.
	match (DryRun, &Wanted) {
		(true, Some(Row)) => {
			let Required:Vec<&str> =
				Row.Required.iter().map(|Each| Each.as_str()).collect();

			let Forbidden:Vec<&str> =
				Row.Forbidden.iter().map(|Each| Each.as_str()).collect();

			println!(
				"constraint Host={} Required=[{}] Forbidden=[{}]",
				Row.Host,
				Required.join(", "),
				Forbidden.join(", ")
			);

			match Store::Selection::Derive(
				&Row,
				&Store::Composition::Defaults(),
				&Store::Capability::Defaults(),
			) {
				Ok(Selection) => {
					println!("selection {}", Selection.Composition);

					match Store::Port::Defaults()
						.into_iter()
						.find(|Each| Each.Id == "Procedure/Export")
					{
						Some(ExportPort) => {
							let Input = Projective::File::Digest_Of(&format!(
								"{}|{}|{}",
								Row.Host,
								Row.Required.join(","),
								Selection.Composition
							));

							match Store::Procedure::Plan(
								&ExportPort,
								&Resolved,
								&Input,
							) {
								Ok(Steps) => {
									println!(
										"export plan {}",
										Store::Procedure::Plan_Digest(&Steps)
									);

									for (Index, Step) in
										Steps.iter().enumerate()
									{
										println!(
											"export step {}/{} {} digest={}",
											Index + 1,
											Steps.len(),
											Step.Id,
											&Step.Digest[..12]
										);
									}
								},

								Err(Cause) => {
									println!("export plan refused: {Cause}");
								},
							}
						},

						None => {
							println!(
								"export plan refused: port `Procedure/Export` \
								 is not declared"
							);
						},
					}
				},

				Err(Cause) => {
					println!("selection refused: {Cause}");
				},
			}
		},

		_ => {},
	}

	// A real run writes the constraint row and derives the selection when the
	// store exists; an absent store is left for the later steps to handle.
	match (DryRun, &Wanted) {
		(false, Some(Row)) => {
			let Root = std::env::current_dir().map_err(|Cause| {
				Enum::Command(format!("current directory: {Cause}"))
			})?;

			let Knowledge = Root.join("Target/Knowledge.redb");

			if !crate::Build::Export::Absent(&Knowledge) {
				Store::Constraint::Write(&Knowledge, &[Row.clone()]).map_err(
					|Cause| {
						Enum::Refused(format!(
							"constraint for profile {Resolved}: {Cause}"
						))
					},
				)?;

				Store::Reducer::Run(&Knowledge, "Selection::Derive").map_err(
					|Cause| {
						Enum::Refused(format!(
							"selection for profile {Resolved}: {Cause}"
						))
					},
				)?;
			}
		},

		_ => {},
	}

	// Print the resolved configuration.
	if Argument.Verbose || DryRun {
		Print(&EnvironmentVariables);
	}

	// A dry run stops here.
	match DryRun {
		true => {
			println!("\nDry run complete. No changes made.");

			return Ok(());
		},

		false => {},
	}

	// A profile with features runs the export procedure through the runner:
	// the plan's hooks execute in order, each step records its outcome, and
	// a fully ran plan settles with one receipt.
	match &Wanted {
		Some(Row) => {
			let Root = std::env::current_dir().map_err(|Cause| {
				Enum::Command(format!("current directory: {Cause}"))
			})?;

			let Knowledge = Root.join("Target/Knowledge.redb");

			let Selection = Store::Selection::Derive(
				Row,
				&Store::Composition::Defaults(),
				&Store::Capability::Defaults(),
			)
			.map_err(|Cause| {
				Enum::Refused(format!(
					"selection for profile {Resolved}: {Cause}"
				))
			})?;

			let ExportPort = Store::Port::Defaults()
				.into_iter()
				.find(|Each| Each.Id == "Procedure/Export")
				.ok_or_else(|| {
					Enum::Refused(format!(
						"export plan refused: port `Procedure/Export` is not \
						 declared"
					))
				})?;

			let Input = Projective::File::Digest_Of(&format!(
				"{}|{}|{}",
				Row.Host,
				Row.Required.join(","),
				Selection.Composition
			));

			let Plan = Store::Procedure::Plan(&ExportPort, &Resolved, &Input)
				.map_err(|Cause| {
				Enum::Refused(format!("export {Resolved}: {Cause}"))
			})?;

			let Release = EnvironmentVariables
				.get("NODE_ENV")
				.is_some_and(|Each| Each == "production");

			let Context = crate::Build::Export::Context {
				BuildArgs:Argument.BuildArgs.clone(),

				Config:Config.clone(),

				Constraint:Row.clone(),

				Environment:EnvironmentVariables.clone(),

				Knowledge:Knowledge.clone(),

				Profile:Resolved.clone(),

				Rest:Constructive::Binary::Fn("Rest", &Root, Release),

				Root:Root.clone(),

				Selection:Selection.clone(),
			};

			let (Steps, Outcome) = crate::Build::Export::Run(&Plan, &Context);

			// Persist the folded steps when the store exists: a `Ran` row for
			// each hook that succeeded and a `Refused` row for the hook that
			// stopped the fold.
			if !crate::Build::Export::Absent(&Knowledge) {
				Store::Step::Write(&Knowledge, &Steps).map_err(|Cause| {
					Enum::Refused(format!(
						"export steps for profile {Resolved}: {Cause}"
					))
				})?;

				// A refused fold leaves the rows behind too, so the derived
				// tables and keys must be current before the run returns.
				crate::Build::Export::Refresh_Derived(&Knowledge).map_err(
					|Cause| {
						Enum::Refused(format!(
							"export derived refresh for profile {Resolved}: \
							 {Cause}"
						))
					},
				)?;
			}

			match Outcome {
				Ok(()) => {
					let Receipt_Id = format!(
						"{}-{}",
						Resolved,
						&Store::Procedure::Plan_Digest(&Steps)[..12]
					);

					let Settled = Store::Procedure::Settle(&Steps, &Receipt_Id)
						.map_err(|Cause| {
							Enum::Refused(format!(
								"export settle for profile {Resolved}: {Cause}"
							))
						})?;

					let Receipt = Store::Procedure::Receipt(&Settled).map_err(
						|Cause| {
							Enum::Refused(format!(
								"export receipt for profile {Resolved}: \
								 {Cause}"
							))
						},
					)?;

					if !crate::Build::Export::Absent(&Knowledge) {
						Store::Step::Write(&Knowledge, &Settled).map_err(
							|Cause| {
								Enum::Refused(format!(
									"export settled steps for profile \
									 {Resolved}: {Cause}"
								))
							},
						)?;

						Store::Receipt::Write(&Knowledge, &[Receipt.clone()])
							.map_err(|Cause| {
							Enum::Refused(format!(
								"export receipt write for profile {Resolved}: \
								 {Cause}"
							))
						})?;

						Store::Reduction::Append(
							&Knowledge,
							"Procedure/Export",
							&Receipt.Output,
							&[],
						)
						.map_err(|Cause| {
							Enum::Refused(format!(
								"export reduction for profile {Resolved}: \
								 {Cause}"
							))
						})?;

						Store::Reducer::Run(&Knowledge, "Key::Collect")
							.map_err(|Cause| {
								Enum::Refused(format!(
									"export keys refresh for profile \
									 {Resolved}: {Cause}"
								))
							})?;
					}

					println!("export settled {Receipt_Id}");

					return Ok(());
				},

				Err(Cause) => {
					return Err(Enum::Refused(format!(
						"export {Resolved}: {Cause}"
					)));
				},
			}
		},

		// A profile without features has no constraint, so no export plan:
		// the legacy path prepares the tree and runs the build.
		None => {},
	}

	// A profile that names the browser product builds the server tree
	// instead of the Tauri app: the product already exists as `Rest server`,
	// so this branch selects it and does not implement it.
	if Web(&Resolved, &Entry) {
		return Server(&Resolved, &EnvironmentVariables);
	}

	// Prepare what the build consumes before it consumes it.
	Prepare(&EnvironmentVariables)?;

	// Execute the build.
	Execute(&Resolved, Config, &EnvironmentVariables, &Argument.BuildArgs)
}

/// List every profile the configuration declares.
fn List(Config:&Configuration::Struct, Verbose:bool) -> Type<()> {
	println!("\nLand Build System - Available Profiles");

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
			Key.contains("bundler")
				|| Key.contains("swc")
				|| Key.contains("oxc")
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
			Entry.Description.as_deref().unwrap_or("No description"),
			Marker.bright_magenta()
		);

		if Verbose {
			match &Entry.Workbench {
				Some(Workbench) => {
					println!("    Workbench: {}", Workbench);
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
							"    {:>20} {} = {}",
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
			"  {:<20} - {}",
			Name.green(),
			Entry.Description.as_deref().unwrap_or("No description")
		);

		if Verbose {
			match &Entry.Workbench {
				Some(Workbench) => {
					println!("    Workbench: {}", Workbench);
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
					"  {:<20} - {}",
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
						println!("  {:<10} -> {}", AliasName.cyan(), Target);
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
fn Show(Name:&str, Config:&Configuration::Struct) -> Type<()> {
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

			println!("  Type: {}", Workbench);

			match &Config.Workbench {
				Some(WorkbenchConfig) => {
					match &WorkbenchConfig.Features {
						Some(Features) => {
							match Features.get(Workbench) {
								Some(Found) => {
									PrintWorkbench(Found);
								},

								None => {},
							}
						},

						None => {},
					}
				},

				None => {},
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
				println!("  {:<25} = {}", Key, Value);
			}
		},

		None => {},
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
		},

		None => {},
	}

	// Build command.
	let BuildCommand = Command(&Resolved, Config);

	println!("\nBuild Command: {}", BuildCommand);

	println!();

	Ok(())
}

/// Print the feature set of one workbench.
fn PrintWorkbench(Found:&crate::Configuration::Workbench::Feature::Struct) {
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
fn Validate(Name:&str, Config:&Configuration::Struct) -> Type<()> {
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
						println!("  - {}", Warning.yellow());
					}
				},
			}

			match Issues.is_empty() {
				true => {},

				false => {
					println!("\n{} Issues:", Issues.len().to_string().red());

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
	match crate::Runtime::Root::Fn().ok().and_then(|LandRoot| {
		crate::Build::Route::For_Profile(&LandRoot, &Resolved).ok().flatten()
	}) {
		Some(Row) => {
			println!("Route: {}\n", crate::Build::Route::Summary(&Row))
		},

		None => {},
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
				println!("  {} = {}", Key.green(), Value);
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

				println!("  {} {}", Status, Feature);
			}
		},

		None => {},
	}

	println!();

	Ok(())
}

/// Print the header of one build.
fn Header(Name:&str, Entry:&Profile) {
	println!("\n========================================");

	println!("Land Build: {}", Name);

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
fn Print(EnvironmentVariables:&HashMap<String, String>) {
	println!("\nResolved Environment:");

	let mut SortedEnvironment:Vec<_> = EnvironmentVariables.iter().collect();

	SortedEnvironment.sort_by_key(|(Key, _)| Key.as_str());

	for (Key, Value) in SortedEnvironment {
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
		Some(CLIConfig) => {
			match CLIConfig.ProfileAliases.get(Name) {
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

/// Merge the environment with the dual-path rule.
fn Dual(
	Entry:&Profile,

	Config:&Configuration::Struct,

	MergeEnvironment:bool,

	Overrides:&[(String, String)],
) -> HashMap<String, String> {
	let mut Environment = HashMap::new();

	// The compiler every profile uses unless a later layer says otherwise.
	// Rest compiles a project once per root (~6 s for the whole editor) where
	// esbuild's loader is the slower path, so it is the default rather than an
	// opt-in: a profile, a template or `--Env Compiler=...` still wins.
	Environment
		.entry("Compiler".to_string())
		.or_insert_with(|| "Rest".to_string());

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

/// Whether a variable belongs to the build system.
fn Relevant(Key:&str) -> bool {
	if crate::Run::Environment::Workbench::Names.contains(&Key) {
		return true;
	}

	matches!(
		Key,
		"Bundle"
			| "CargoFeatures"
			| "Clean"
			| "CocoonEsbuildDefine"
			| "Compile"
			| "Debug"
			| "Dependency"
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

/// Whether a profile builds the node server product instead of the Tauri app.
///
/// The `web-browser` profile is the browser deployment without Tauri
/// dependencies; a profile that declares the same shape under another name
/// (workbench `Browser` with `tauri_ipc` and `mountain_providers` off) is
/// the same product.
fn Web(Name:&str, Entry:&Profile) -> bool {
	if Name == "web-browser" {
		return true;
	}

	let Browser = Entry.Workbench.as_deref() == Some("Browser");

	let NoTauri = Entry.Features.as_ref().is_some_and(|Each| {
		M!(Each |> Key("tauri_ipc")) == Some(&false)
			&& M!(Each |> Key("mountain_providers")) == Some(&false)
	});

	Browser && NoTauri
}

/// Build the node server product for a browser profile: `Rest server` owns
/// the compile, the placements, the atomic swap and the `Rest/Tree` publish.
///
/// Refuses a junction that stays waiting or stale after the producer ran when
/// the store exists, naming the profile (mechanism: `Result` from
/// `Store::Junction::Close`); without a store the producer runs directly.
fn Server(Name:&str, Environment:&HashMap<String, String>) -> Type<()> {
	let Root = std::env::current_dir().map_err(|Cause| {
		Enum::Command(format!("current directory: {Cause}"))
	})?;

	let Program = Constructive::Binary::Fn(
		"Rest",
		&Root,
		Environment
			.get("NODE_ENV")
			.map(|Each| Each == "production")
			.unwrap_or(false),
	);

	let Pairs:Vec<(&str, &str)> = Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	println!("\nExecuting: {} server (profile {})", Program, Name);

	let Knowledge = Root.join("Target/Knowledge.redb");

	let Variant = M!(Environment.get("Product").cloned() |> Default);

	let Need = Store::Poll::Need { From:"Rest", Kind:"Tree", Variant:&Variant };

	let Engine = Rest_Producer {
		Directory:Root.join("Element/Rest"),

		Environment:Pairs
			.iter()
			.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
			.collect(),

		Program,
	};

	match !crate::Build::Export::Absent(&Knowledge) {
		true => {
			Store::Junction::Close(&Knowledge, &Need, &Engine).map_err(
				|Cause| {
					Enum::Refused(format!(
						"Rest/Tree for profile {Name}: {Cause}"
					))
				},
			)?;
		},

		// No store yet: there is nothing to verify the tree against, so the
		// producer runs directly.
		false => {
			Store::Junction::Producer::Produce(&Engine, Need, &Knowledge)
				.map_err(|Cause| {
					Enum::Refused(format!(
						"Rest/Tree for profile {Name}: {Cause}"
					))
				})?;
		},
	}

	println!(
		"\n{}\nThe server tree is at Element/Rest/Target/Microsoft/VSCode.",
		"Build completed successfully!".green()
	);

	Ok(())
}

/// Ensure `Rest/Tree` is current before a build consumes it.
///
/// Closes the `Rest/Tree` junction through `Rest_Producer` with the same seam
/// `Server()` uses, or runs the producer directly when no store exists.
///
/// Refuses a producer that runs and leaves the need waiting when the store
/// exists (mechanism: `Result` from `Store::Junction::Close`); without a store
/// the producer runs directly.
fn Prepare(Environment:&HashMap<String, String>) -> Type<()> {
	let Root = std::env::current_dir().map_err(|Cause| {
		Enum::Command(format!("current directory: {Cause}"))
	})?;

	let Knowledge = Root.join("Target/Knowledge.redb");

	let Release = Environment
		.get("NODE_ENV")
		.map(|Each| Each == "production")
		.unwrap_or(false);

	let Need = Store::Poll::Need { From:"Rest", Kind:"Tree", Variant:"" };

	// The Rest tree is a function of the Product gate. Reuse it when the
	// previous build already produced the same Product; a different Product
	// (or a missing marker) runs the producer again.
	let Product = Environment
		.get("Product")
		.cloned()
		.unwrap_or_default();

	let Marker = Root.join("Element/Rest/Target/.LandRestProduct");

	let Tree = Root.join("Element/Rest/Target/Microsoft/VSCode/out/vs");

	if Tree.exists()
		&& std::fs::read_to_string(&Marker).ok().as_deref()
			== Some(Product.as_str())
	{
		println!(
			"\nReusing: Rest/Tree for Product={} (marker {})",
			Product,
			Marker.display()
		);

		return Ok(());
	}

	if !crate::Build::Export::Absent(&Knowledge) {
		let One = Store::Junction::Fn(&Knowledge, &Need).map_err(|Cause| {
			Enum::Refused(format!("poll Rest/Tree: {Cause}"))
		})?;

		if One.State == Store::Junction::State::Closed {
			return Ok(());
		}

		println!("\n{} {}", "Preparing:".bold(), One.Sentence());
	}

	let Engine = Rest_Producer {
		Directory:Root.join("Element/Rest"),

		Environment:Vec::new(),

		Program:Constructive::Binary::Fn("Rest", &Root, Release),
	};

	let Outcome = match !crate::Build::Export::Absent(&Knowledge) {
		true => Store::Junction::Close(&Knowledge, &Need, &Engine)
			.map(|_| ())
			.map_err(Enum::Refused),

		// No store yet: there is nothing to verify the tree against, so the
		// producer runs directly.
		false => Store::Junction::Producer::Produce(&Engine, Need, &Knowledge)
			.map_err(Enum::Refused),
	};

	if Outcome.is_ok() {
		let _ = std::fs::write(&Marker, &Product);
	}

	Outcome
}

/// The producer side of the `Rest/Tree` junction: the one place that knows how
/// the tree is made.
///
/// The profile environment is the producer's input: every pair is passed to
/// `Rest server`, so the tree closed through the seam is the one the profile
/// asked for. `Prepare()` passes an empty environment because the Tauri path
/// has no profile to resolve one from.
struct Rest_Producer {
	/// The resolved `Rest` binary to run as `Rest server`.
	Program:String,

	/// The `Element/Rest` directory the server runs in.
	Directory:PathBuf,

	/// The profile environment pairs passed to the server process.
	Environment:Vec<(String, String)>,
}

impl Store::Junction::Producer for Rest_Producer {
	fn Produce(
		&self,

		_Need:Store::Poll::Need<'_>,

		_Store:&std::path::Path,
	) -> Result<(), String> {
		let Pairs:Vec<(&str, &str)> = self
			.Environment
			.iter()
			.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
			.collect();

		let Code =
			Stream::Fn(&self.Program, &["Server"], &self.Directory, &Pairs)
				.map_err(|Cause| {
					format!("Rest server could not run: {Cause}")
				})?;

		match Code == 0 {
			true => Ok(()),

			false => {
				Err(format!(
					"Rest server exited {Code}: the tree Sky consumes was not \
					 rebuilt"
				))
			},
		}
	}
}

/// Start the Maintain binary in legacy mode with the resolved environment.
///
/// # Errors
///
/// Returns `Enum::Command` when the current directory or child process cannot
/// be resolved, when the child cannot start, or when the child exits non-zero.
pub(crate) fn Execute(
	Name:&str,

	Config:&Configuration::Struct,

	EnvironmentVariables:&HashMap<String, String>,

	BuildArgs:&[String],
) -> Type<()> {
	// The command this profile kind runs.
	let BuildCommand = Command(Name, Config);

	// Whether the command is a debug build.
	let IsDebug = BuildCommand.to_lowercase().contains("--debug");

	// The Maintain binary expects `Legacy -- <build command> [args...]`: the
	// passthrough is a verb now, so the legacy path is named before the `--`
	// rather than being the root parser's only reading.
	//
	// The command comes from the profile (`BuildCommands`) or the kind's
	// fallback, never a literal in this orchestrator: a profile that names a
	// non-Tauri command runs that command instead of `pnpm tauri build`.
	let mut MaintainArgs = vec!["Legacy".to_string(), "--".to_string()];

	MaintainArgs
		.extend(BuildCommand.split_whitespace().map(|Each| Each.to_string()));

	let IsTauri = BuildCommand.contains("tauri");

	match IsDebug && IsTauri {
		true => {
			// The profile's build command already carries `--debug` (that is
			// what `IsDebug` reads), so only the bundle set is added here.
			// A debug build is not shipped. `bundle.targets` in the generated
			// configuration says the same thing, but the CLI decides the
			// bundle set before the crate's build script rewrites that file,
			// so the flag is what actually prevents a disk image - which then
			// fails whenever a previous image is still mounted.
			MaintainArgs.push("--bundles".to_string());

			MaintainArgs.push("app".to_string());
		},

		false => {},
	}

	MaintainArgs.extend(BuildArgs.iter().cloned());

	// Tauri reads `tauri.conf.json` before `Build.rs` rewrites it. Pass the
	// effective tier-dependent shape on the command line so the bundler and
	// the build script cannot disagree about the asset layout.
	match IsTauri {
		true => {
			// R24: a failed override resolution must refuse the build, never
			// silently omit `--config` and let the bundler read a stale
			// `tauri.conf.json` while the build script rewrites it.
			let Override = TauriConfigOverride(EnvironmentVariables)
				.map_err(|Cause| Enum::Refused(Cause))?;

			MaintainArgs.push("--config".to_string());

			MaintainArgs.push(Override);
		},

		false => {},
	}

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

	let SeamCwd = std::env::current_dir().map_err(|Cause| {
		Enum::Refused(format!("No working directory: {}", Cause))
	})?;

	// The path to the Maintain binary: absolute, profile-ordered.
	let MaintainBinary =
		Constructive::Binary::Fn("Maintain", &SeamCwd, !IsDebug);

	// The store binary the Sky build polls and publishes with: the same
	// profile-ordered rule, so the build and its store step cannot disagree.
	let StoreBinary = Constructive::Binary::Fn("store", &SeamCwd, !IsDebug);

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
		},

		false => {
			Err(Enum::Command(format!("Build failed with exit code: {}", Code)))
		},
	}
}

/// The tier-dependent Tauri configuration shape, resolved before the CLI
/// starts: `TierSchemeAssets` selects the host (`Tauri` on disk, `Tauri-Embed`
/// embedded) whose `Host` and `Host_Entry` records give `frontendDist` and
/// the resource map. The `Server` product selects `Tauri-Server`, which
/// places the node server tree and embeds no frontend (its `FrontendDist` is
/// the server URL).
///
/// # Errors
///
/// Returns a refusal message when the working directory, the product
/// environment, or the `Host`/`Host_Entry` store reads fail, or when the
/// selected host row is absent. The caller refuses the build instead of
/// silently dropping `--config`.
fn TauriConfigOverride(Environment:&HashMap<String, String>) -> Result<String, String> {
	let Cwd = std::env::current_dir().map_err(|Cause| {
		format!("TauriConfigOverride: no working directory: {Cause}")
	})?;

	let NodeEnv = M!(Environment
		|> Key("NODE_ENV")
		|> Map(|Each| Each.as_str())
		|> Default);

	let ProfileName = M!(Environment
		|> Key("Profile")
		|> Map(|Each| Each.as_str())
		|> Default);

	let Release = NodeEnv == "production"
		|| ProfileName.contains("release")
		|| ProfileName.contains("Release");

	let Resolved =
		crate::Codegen::Product::Environment::WithProduction(&Cwd, Release)
			.map_err(|Cause| {
				format!("TauriConfigOverride: product environment: {Cause}")
			})?;

	let TierSchemeAssets = M!(Environment
		|> Key("TierSchemeAssets")
		|> Clone
		|> Or_Else(|| M!(Resolved |> Key("TierSchemeAssets") |> Clone))
		|> Or(String::from("Embedded")));

	let Disk = TierSchemeAssets == "FileSystem";

	let Variant = M!(Environment
		|> Key("Variant")
		|> Clone
		|> Or_Else(|| M!(Resolved |> Key("Variant") |> Clone))
		|> Default);

	let Host = match M!(Environment
		|> Key("Product")
		|> Map(|Each| Each.as_str())
		|> Default)
		== "Server"
	{
		true => "Tauri-Server",

		false => match Disk {
			true => "Tauri",

			false => "Tauri-Embed",
		},
	};

	let Hosts = Store::Host::Defaults();

	let HostRow = Hosts.into_iter().find(|Each| Each.Id == Host).ok_or_else(
		|| format!("TauriConfigOverride: no Host row `{Host}` in Store::Host"),
	)?;

	let mut Resources = serde_json::Map::new();

	for Entry in Store::Host::Entry::Defaults() {
		if Entry.Host != Host || Entry.Mode != "Disk" {
			continue;
		}

		// A named variant places only its own Sky/Target entry.
		if !Variant.is_empty()
			&& matches!(
				Entry.To.as_str(),
				"Favicon" | "Isolation" | "Manifest.json"
			)
			&& Entry.To != Variant
		{
			continue;
		}

		// Tauri resolves resource keys relative to `Element/Mountain`, where
		// `tauri.conf.json` lives; the record holds the repo-relative address.
		let Key = match Entry.From.strip_prefix("Element/Mountain/") {
			Some(Rest) => Rest.to_string(),

			None => {
				match Entry.From.strip_prefix("Element/") {
					Some(Rest) => format!("../{}", Rest),

					None => Entry.From.clone(),
				}
			},
		};

		Resources.insert(Key, serde_json::Value::String(Entry.To));
	}

	// The FileSystem host row leaves `FrontendDist` empty; never pass `null`
	// (Tauri then serves no index.html and the window is blank): keep the Sky
	// target as the asset resolver root for both tier schemes.
	let FrontendDist = match HostRow.FrontendDist.is_empty() {
		true => serde_json::Value::String(String::from("../Sky/Target")),

		false => serde_json::Value::String(HostRow.FrontendDist),
	};

	let Config = serde_json::json!({
		"build": { "frontendDist": FrontendDist },
		"bundle": { "resources": serde_json::Value::Object(Resources) },
	});

	Ok(Config.to_string())
}
