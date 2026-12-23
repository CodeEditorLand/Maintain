//! # Build::CLI: the configuration-driven build
//!
//! ## Contract
//!
//! - `Fn(&Struct, Option<Verb>) -> Type<()>`: loads the optional configuration
//!   (default `.vscode/land-config.json`; an absent file uses an empty root so
//!   Route-record profiles still resolve), takes the per-store build lock
//!   (`Build::Lock`, `Target/Build.lock`) for a real build (not a dry run or a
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
//!   when the store exists (mechanism: `Result` from `Store::Junction::Close`);
//!   without a store the producer runs directly.
//! - `Relevant`: whether a key belongs to the build system, read from
//!   `Common::Environment::Keys::Build`.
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
//! `Prepare_Embedded_Frontend` are `pub(crate)` and shared with `Run::CLI`
//! and `Run::Process::Orchestrate`;
//! `List`,
//! `Show`, `Validate`, `Resolve`, `Header`, `Print`, `Alias`, `Command`,
//! `Dual`, `Overrides` and `Print_Workbench` live in
//! `Configuration::Profile::CLI`; `Execute` is `pub(crate)` and is also called
//! by `Build::Export`.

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

	let Shell = match crate::Build::Variant::Resolve(
		&LandRoot,
		Some(
			Argument
				.Variant
				.as_deref()
				.or(Argument.Flavor.as_deref())
				.unwrap_or("Mountain"),
		),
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

		Verb::ListProfiles { Verbose } => {
			crate::Configuration::Profile::CLI::List(
				"Land Build System - Available Profiles",
				Config,
				*Verbose,
				"  ",
				"    ",
				true,
			)?;

			Route_Profiles(Config)
		},

		Verb::ShowProfile { Profile } => {
			match crate::Configuration::Profile::CLI::Show(
				Profile, Config, "  ", true, true,
			) {
				Ok(()) => Ok(()),

				Err(Cause) => Route_Show(Profile, &Cause),
			}
		},

		Verb::ValidateProfile { Profile } => {
			crate::Configuration::Profile::CLI::Validate(
				Profile, Config, "  ", true,
			)
		},

		Verb::Resolve { Profile, Format: _Format } => {
			crate::Configuration::Profile::CLI::Resolve(
				Profile, Config, "  ", true,
			)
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
	let Resolved = crate::Configuration::Profile::CLI::Alias(Name, Config);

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
	crate::Configuration::Profile::CLI::Header("Build", &Resolved, &Entry);

	if let Some(Row) = &Route {
		println!("Route: {}", crate::Build::Route::Summary(Row));
	}

	// Resolve the environment with the dual-path merge.
	let mut EnvironmentVariables = crate::Configuration::Profile::CLI::Dual(
		&Entry,
		Config,
		Argument.MergeEnvironment,
		&Argument.EnvironmentOverride,
		Relevant,
	);

	// The compiler every profile uses unless a later layer says otherwise.
	// Rest compiles a project once per root (~6 s for the whole editor), so it
	// is the default rather than an opt-in: a profile, a template or
	// `--Env Compiler=...` still wins.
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

	// The Route record is authoritative for the route keys; profile env keeps
	// its own keys (Bundle/Clean/Compile/tiers).
	if let Some(Row) = &Route {
		for (Key, Value) in crate::Build::Route::Env_Pairs(Row) {
			EnvironmentVariables.insert(Key.to_string(), Value);
		}
	}

	// Route-only profiles (and configured profiles without a feature set) have
	// no profile environment of their own. Give them the shared build defaults
	// without overriding anything a profile, template or CLI override already
	// supplied.
	Featureless_Defaults(
		&Resolved,
		Entry.Features.is_some(),
		&mut EnvironmentVariables,
	);

	// Resolve the one Rest–Sky plan row after the Route environment is merged,
	// then publish its LandBundle* pairs for the bundle step and Sky.
	let Decision = crate::Build::Decision::Resolve(
		&Resolved,
		Route.as_ref(),
		&EnvironmentVariables,
	)?;

	for (Key, Value) in crate::Build::Decision::Env_Pairs(&Decision) {
		EnvironmentVariables.insert(Key.to_string(), Value);
	}

	println!("Decision: {}", crate::Build::Decision::Summary(&Decision));

	// Derive every generated mirror from its source registry before the build
	// consumes it (channel registry, channel routes, defines, IPC handlers,
	// stubs, Sky events, product identity, tier and swallow rules): the build
	// system is the only producer, so no mirror is hand-edited or hand-synced.
	if !DryRun {
		crate::Build::Derive::Fn(&LandRoot)?;

		// The verification manifest is the stored expectation the Water harness
		// compares against; derive it from the Route row, product identity,
		// host resolution and discard vocabulary before the build consumes
		// them.
		if let Some(Row) = &Route {
			crate::Build::Verify::Fn(
				&LandRoot,
				&Resolved,
				Row,
				&EnvironmentVariables,
			)?;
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
						.find(|Each| Each.ID == "Procedure/Export")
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
											Step.ID,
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
		crate::Configuration::Profile::CLI::Print(&EnvironmentVariables, "  ");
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
				.find(|Each| Each.ID == "Procedure/Export")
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

			crate::Build::Procedure::Finish(
				&Knowledge,
				&Steps,
				Outcome,
				!crate::Build::Export::Absent(&Knowledge),
				&crate::Build::Procedure::Settle {
					Name:"export",

					Procedure:"Procedure/Export",

					Receipt_Prefix:&Resolved,

					Subject:&Resolved,

					Scope:&format!("profile {Resolved}"),
				},
			)?;

			return Ok(());
		},

		// A profile without features has no constraint, so no export plan:
		// the legacy path prepares the tree and runs the build.
		None => {},
	}

	// A profile whose route has a non-Tauri shell (Browser, Node) builds the
	// server tree instead of the Tauri app: the product already exists as
	// `Rest server`, so this branch selects it and does not implement it.
	let Server_Shell = Route.as_ref().is_some_and(|Row| {
		matches!(
			Row.Preset.as_str(),
			"ServerBrowser"
				| "ServerNode"
				| "WorkerBrowser"
				| "GroveWeb"
				| "Headless"
				| "HeadlessWorker"
		)
	});

	if Web(&Resolved, &Entry) || Server_Shell {
		return Server(&Resolved, &EnvironmentVariables);
	}

	// Prepare what the build consumes before it consumes it.
	Prepare(&EnvironmentVariables)?;

	// Execute the build.
	Execute(&Resolved, Config, &EnvironmentVariables, &Argument.BuildArgs)?;

	Size(&Resolved, &EnvironmentVariables);

	Ok(())
}

/// Print the part sizes of the built product (one `size` receipt per build).
fn Size(Profile:&str, Environment:&HashMap<String, String>) {
	let Ok(Root) = std::env::current_dir() else {
		return;
	};

	let Product = Environment.get("Product").cloned().unwrap_or_default();

	let Rest_Tree = Root.join("Element/Rest/Target/Microsoft/VSCode");

	let mut Parts:Vec<(&str, PathBuf)> = vec![
		("rest/out", Rest_Tree.join("out")),
		("rest/extensions", Rest_Tree.join("extensions")),
		("rest/node_modules", Rest_Tree.join("node_modules")),
	];

	// The bundle layout follows the host Tauri builds for: a `.app` on macOS,
	// an installer directory on Windows and Linux. A macOS-only path reports
	// nothing on the other hosts.
	let Bundles:&[&str] = match std::env::consts::OS {
		"macos" => &["bundle/macos/Mountain.app"],

		"windows" => &["bundle/nsis", "bundle/msi"],

		_ => &["bundle/deb", "bundle/rpm", "bundle/appimage"],
	};

	for Tier in ["debug", "release"] {
		let Base = Root.join("Target").join(Tier);

		let Bundle = Bundles
			.iter()
			.map(|Relative| Base.join(*Relative))
			.find(|Each| Each.is_dir());

		let Some(Bundle) = Bundle else {
			continue;
		};

		Parts.push(("app", Bundle.clone()));

		match std::env::consts::OS {
			"macos" => {
				Parts.push((
					"app/shell",
					Bundle.join("Contents/MacOS/Mountain"),
				));

				Parts.push(("app/node", Bundle.join("Contents/MacOS/node")));

				Parts
					.push(("app/resources", Bundle.join("Contents/Resources")));
			},

			"windows" => {
				Parts.push((
					"app/shell",
					Base.join(format!(
						"Mountain{}",
						std::env::consts::EXE_SUFFIX
					)),
				));
			},

			_ => {
				Parts.push(("app/shell", Base.join("Mountain")));
			},
		}

		break;
	}

	println!("\nsize	{Profile}	product={Product}");

	for (Name, At) in Parts {
		if let Ok(Bytes) = Dir_Bytes(&At) {
			println!("	{Name}	{:.1} MB", Bytes as f64 / 1_048_576.0);
		}
	}
}

/// Total bytes of a file or a tree.
fn Dir_Bytes(At:&std::path::Path) -> std::io::Result<u64> {
	let Meta = std::fs::metadata(At)?;

	if Meta.is_file() {
		return Ok(Meta.len());
	}

	let mut Total = 0u64;

	for Entry in std::fs::read_dir(At)? {
		Total += Dir_Bytes(&Entry?.path()).unwrap_or(0);
	}

	Ok(Total)
}

/// Whether a variable belongs to the build system.
fn Relevant(Key:&str) -> bool {
	crate::Configuration::Profile::CLI::Relevant(
		Key,
		&[Common::Environment::Keys::Build],
	)
}

/// Apply the default build environment for a profile without a feature set
/// (a route-only profile or the standalone run). `HasFeatures` is true when
/// the profile declares its own feature map, in which case its environment is
/// authoritative and no default is supplied.
pub(crate) fn Featureless_Defaults(
	Profile:&str,

	HasFeatures:bool,

	Environment:&mut HashMap<String, String>,
) {
	if HasFeatures {
		return;
	}

	let Lower = Profile.to_ascii_lowercase();

	let Production = Lower.starts_with("production")
		|| Lower.starts_with("release")
		|| Environment
			.get("NODE_ENV")
			.map(|Value| Value == "production")
			.unwrap_or(false);

	let Defaults:[(&str, &str); 5] = [
		(
			"NODE_ENV",
			match Production {
				true => "production",

				false => "development",
			},
		),
		("NODE_VERSION", "22"),
		("Bundle", "true"),
		("Clean", "true"),
		(
			"Compile",
			match Production {
				true => "true",

				false => "false",
			},
		),
	];

	for (Key, Value) in Defaults {
		Environment.entry(Key.to_string()).or_insert_with(|| Value.to_string());
	}
}

/// Fold the Rest tree digest and the Rest-bundle request cache key into the
/// raw `Increment`, then publish the provider-owned `__INCREMENT__`, `__DEV__`,
/// `__TRACK_DISPOSABLES__` and `__LAND_DEFINES__` globals for every child
/// process (turbo, Sky, Cocoon, Tauri). Shared by `Maintain Build` and
/// `Maintain Run`.
pub(crate) fn Publish_Environment(
	Cwd:&std::path::Path,

	Environment:&mut HashMap<String, String>,
) {
	// The Worker bakes `__INCREMENT__` into the service worker's cache names.
	// Pass the Rest tree digest as the raw `Increment` when the caller did not
	// supply one; the canonical shape (prefix and fallback) is owned by
	// `Common::Build::Increment`, which Rest Compile and Maintain Pages
	// consume. Leaving it unset on a failed digest lets that provider choose
	// the fallback instead of pinning every rebuild to `Unversioned`.
	if Environment
		.get("Increment")
		.map(|Value| Value.trim().is_empty())
		.unwrap_or(true)
	{
		let Rest = Cwd.join("Element/Rest/Target/Microsoft/VSCode/out");

		if let Ok(Digest) = Store::Publish::Digest(&Rest) {
			if !Digest.trim().is_empty() {
				Environment.insert(String::from("Increment"), Digest);
			}
		}
	}

	// The Sky/Worker cache must also invalidate when the Rest bundle changes
	// even if the compiled Rest tree digest did not: fold the request cache key
	// and manifest digest into the raw `Increment` that `__INCREMENT__` derives
	// from.
	if let Some(Cache_Key) = Environment.get("LandBundleCacheKey").cloned() {
		let Manifest_Digest = Environment
			.get("LandBundleManifestDigest")
			.cloned()
			.unwrap_or_default();

		let Bundle_Key = match Manifest_Digest.trim().is_empty() {
			true => Cache_Key,

			false => format!("{Cache_Key}|{Manifest_Digest}"),
		};

		if !Bundle_Key.trim().is_empty() {
			let Current =
				Environment.get("Increment").cloned().unwrap_or_default();

			let Combined = match Current.trim().is_empty() {
				true => Bundle_Key,

				false => {
					Projective::File::Digest_Of(&format!(
						"{Current}|{Bundle_Key}"
					))
				},
			};

			Environment.insert(String::from("Increment"), Combined);
		}
	}

	// Resolve the provider-owned globals once for the whole build environment:
	// the raw digest travels as `Increment`; the final `__INCREMENT__`,
	// `__DEV__` and `__TRACK_DISPOSABLES__` values travel to every child
	// (turbo, Sky, Cocoon, Tauri).
	let (Increment, Dev, Track, Defines) = {
		let mut Env:std::collections::HashMap<String, String> =
			std::env::vars().collect();

		Env.extend(
			Environment.iter().map(|(Key, Value)| (Key.clone(), Value.clone())),
		);

		(
			Common::Build::Increment::Resolve(&Env),
			Common::Build::Dev::Resolve(&Env),
			Common::Build::Dev::Track(&Env),
			Common::Build::Define::Json(&Env),
		)
	};

	Environment.insert(String::from("__INCREMENT__"), Increment);

	Environment.insert(String::from("__DEV__"), Dev.to_string());

	Environment
		.insert(String::from("__TRACK_DISPOSABLES__"), Track.to_string());

	Environment.insert(String::from("__LAND_DEFINES__"), Defines);
}

/// Build the Sky pages and materialize the embedded frontend before Tauri
/// validates `frontendDist` (`Target/frontend`). `Maintain Run`'s Tauri dev
/// path calls this before `pnpm tauri dev`; `Maintain Build` performs the same
/// steps with its full child environment.
pub(crate) fn Prepare_Embedded_Frontend(
	LandRoot:&std::path::Path,

	Environment:&HashMap<String, String>,

	IsDebug:bool,
) -> Type<()> {
	let MaintainBinary =
		Constructive::Binary::Fn("Maintain", LandRoot, !IsDebug);

	let StoreBinary = Constructive::Binary::Fn("Store", LandRoot, !IsDebug);

	let RestBinary = Constructive::Binary::Fn("Rest", LandRoot, !IsDebug);

	let mut Pairs:Vec<(&str, &str)> = Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	Pairs.push(("MaintainBinary", MaintainBinary.as_str()));

	Pairs.push(("StoreBinary", StoreBinary.as_str()));

	Pairs.push(("RestBinary", RestBinary.as_str()));

	Pairs.push(("MAINTAIN_CLI_MERGED", "true"));

	println!("\nPreparing Sky pages and embedded frontend...");

	let SkyArgs =
		["run", "prepublishOnly", "--filter=@codeeditorland/sky", "--force"];

	let SkyCode =
		Stream::Fn("pnpm", &SkyArgs, LandRoot, &Pairs).map_err(|Cause| {
			Enum::Command(format!("Failed to build Sky pages: {Cause}"))
		})?;

	if SkyCode != 0 {
		return Err(Enum::Command(format!(
			"Sky pages build failed with exit code: {SkyCode}"
		)));
	}

	crate::Build::Mountain::Prepare_Frontend(LandRoot).map_err(|Cause| {
		Enum::Refused(format!("frontend preparation: {Cause}"))
	})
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

	(Entry.Workbench.as_deref() == Some("Browser"))
		&& Entry.Features.as_ref().is_some_and(|Each| {
			M!(Each |> Key("tauri_ipc")) == Some(&false)
				&& M!(Each |> Key("mountain_providers")) == Some(&false)
		})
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

	// The Rest tree is a function of the Product gate and of Wind's compiled
	// IPC tables (the workbench bundle inlines the channel registry and route
	// tables). Wind compiles first, then the marker keys on both, so a stale
	// Wind/Target can never be baked into Rest/Tree.
	let Product = Environment.get("Product").cloned().unwrap_or_default();

	Compile_Wind(&Root, Environment, Release)?;

	let WindIPCDigest = Wind_IPC_Digest(&Root);

	let RewriteDigest = Rest_Rewrite_Digest(&Root);

	let MarkerValue = format!("{Product}|{WindIPCDigest}|{RewriteDigest}");

	let Marker = Root.join("Element/Rest/Target/.LandRestProduct");

	if Root.join("Element/Rest/Target/Microsoft/VSCode/out/vs").exists()
		&& std::fs::read_to_string(&Marker).ok().as_deref()
			== Some(MarkerValue.as_str())
	{
		println!(
			"\nReusing: Rest/Tree for Product={} wind-ipc={} rewrite={} (marker {})",
			Product,
			WindIPCDigest,
			RewriteDigest,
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

		// The resolved build environment is the producer's input: `Product`
		// (and `LandPreset`, `Clean`, `Disable`, `DisableUIFixes`,
		// `SourceMaps`) must reach `Rest server`, or the tree is built for
		// the default product instead of the profile's.
		Environment:Environment
			.iter()
			.map(|(Key, Value)| (Key.clone(), Value.clone()))
			.collect(),

		Program:Constructive::Binary::Fn("Rest", &Root, Release),
	};

	let Outcome = match !crate::Build::Export::Absent(&Knowledge) {
		true => {
			Store::Junction::Close(&Knowledge, &Need, &Engine)
				.map(|_| ())
				.map_err(Enum::Refused)
		},

		// No store yet: there is nothing to verify the tree against, so the
		// producer runs directly.
		false => {
			Store::Junction::Producer::Produce(&Engine, Need, &Knowledge)
				.map_err(Enum::Refused)
		},
	};

	if Outcome.is_ok() {
		let _ = std::fs::write(&Marker, &MarkerValue);
	}

	Outcome
}

/// Build Cocoon's bootstrap bundle when the route spawns the Cocoon extension
/// host (`ExtensionHost` is `CocoonNode` or `CocoonInProcess`), so a fresh
/// build produces
/// `Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js` before Tauri
/// packages the `Cocoon/` resources.
fn Compile_Cocoon(
	Root:&std::path::Path,

	Environment:&HashMap<String, String>,

	Release:bool,
) -> Type<()> {
	let Preset_Name = Environment
		.get("LandPreset")
		.cloned()
		.filter(|Each| !Each.trim().is_empty())
		.unwrap_or_else(|| String::from("Sidecar"));

	if !matches!(
		crate::Build::Route::Preset_Row(Root, &Preset_Name)?
			.ok_or_else(|| {
				Enum::Refused(format!(
					"cocoon: no route preset `{Preset_Name}` for the extension host"
				))
			})?
			.ExtensionHost
			.as_str(),
		"CocoonNode" | "CocoonInProcess"
	) {
		return Ok(());
	}

	let CocoonDirectory = Root.join("Element/Cocoon");

	let Script = CocoonDirectory.join("Source/prepublishOnly.sh");

	if !Script.is_file() {
		return Err(Enum::Refused(format!(
			"cocoon: missing {}",
			Script.display()
		)));
	}

	// Build the child `PATH` with the host separator (`std::env::join_paths`)
	// and prepend the resolved POSIX shell's directory, so a plain
	// cmd/PowerShell host without Git for Windows on `PATH` can still run the
	// script and the package scripts it starts.
	let CocoonPath = crate::Runtime::Shell::Path(&[
		CocoonDirectory.join("node_modules").join(".bin"),
		Root.join("node_modules").join(".bin"),
	]);

	// The script and the package scripts it starts use `Rest` (through
	// `RestBinary` or `../../Target/debug/Rest`); pass the host-suffixed
	// resolved binary so Windows does not need a bare `Rest` on `PATH`.
	let RestBinary = match Environment.get("RestBinary") {
		Some(Value) => Value.clone(),

		None => {
			Spatial::Path::Slash(&Constructive::Binary::Fn(
				"Rest", Root, Release,
			))
		},
	};

	let Status = std::process::Command::new(crate::Runtime::Shell::Program())
		.arg("Source/prepublishOnly.sh")
		.current_dir(&CocoonDirectory)
		.envs(
			Environment.iter().map(|(Key, Value)| (Key.clone(), Value.clone())),
		)
		.env("RestBinary", RestBinary)
		.env("PATH", CocoonPath)
		.status()
		.map_err(|Cause| {
			Enum::Command(format!("cocoon prepublishOnly: {Cause}"))
		})?;

	if !Status.success() {
		return Err(Enum::Refused(format!(
			"cocoon prepublishOnly failed: {Status}"
		)));
	}

	Ok(())
}

/// Compile Wind (Rest compile + tsc) so its `Target/IPC` tables are current
/// before any consumer (Rest tree, polyfill bundle) reads them.
fn Compile_Wind(
	Root:&std::path::Path,

	Environment:&HashMap<String, String>,

	Release:bool,
) -> Type<()> {
	let WindDirectory = Root.join("Element/Wind");

	// Same child `PATH` rule as Cocoon: host separator and the resolved shell
	// directory, never a literal `:`.
	let WindPath = crate::Runtime::Shell::Path(&[WindDirectory
		.join("node_modules")
		.join(".bin")]);

	// The script and the package scripts it starts use `Rest` (through
	// `RestBinary` or `../../Target/debug/Rest`); pass the host-suffixed
	// resolved binary so Windows does not need a bare `Rest` on `PATH`.
	let RestBinary = match Environment.get("RestBinary") {
		Some(Value) => Value.clone(),

		None => {
			Spatial::Path::Slash(&Constructive::Binary::Fn(
				"Rest", Root, Release,
			))
		},
	};

	let WindStatus =
		std::process::Command::new(crate::Runtime::Shell::Program())
			.arg("Source/prepublishOnly.sh")
			.current_dir(&WindDirectory)
			.envs(
				Environment
					.iter()
					.map(|(Key, Value)| (Key.clone(), Value.clone())),
			)
			.env("RestBinary", RestBinary)
			.env("PATH", WindPath)
			.status()
			.map_err(|Cause| {
				Enum::Command(format!("wind prepublishOnly: {Cause}"))
			})?;

	if !WindStatus.success() {
		return Err(Enum::Refused(format!(
			"wind prepublishOnly failed: {WindStatus}"
		)));
	}

	Ok(())
}

/// Digest of the Rest Rewrite program and polyfill sources: the Rest tree
/// applies them to the VS Code tree (and the Rest binary embeds them), so the
/// tree marker keys on it and a Rewrite change rebuilds the tree instead of
/// reusing a stale `workbench.js`.
fn Rest_Rewrite_Digest(Root:&std::path::Path) -> String {
	let mut Hasher = std::collections::hash_map::DefaultHasher::new();

	let mut Paths:Vec<std::path::PathBuf> = Vec::new();

	Collect_Rewrite_Sources(
		&Root.join("Element/Rest/Configuration/Source/Rewrite"),
		&mut Paths,
	);

	// Hash the repository-relative, slash-normalised path: an absolute path
	// would make the marker differ per checkout root and per host separator.
	let mut Entries:Vec<(String, std::path::PathBuf)> = Paths
		.into_iter()
		.map(|Path| (Spatial::Path::Relative_Or(Root, &Path), Path))
		.collect();

	Entries.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	for (Relative, Path) in Entries {
		std::hash::Hash::hash(&Relative, &mut Hasher);

		if let Ok(Bytes) = std::fs::read(&Path) {
			std::hash::Hash::hash(&Bytes, &mut Hasher);
		}
	}

	format!("{:016x}", std::hash::Hasher::finish(&Hasher))
}

/// Collects every `.ts` source under `Dir` into `Out`.
fn Collect_Rewrite_Sources(
	Dir:&std::path::Path,

	Out:&mut Vec<std::path::PathBuf>,
) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Collect_Rewrite_Sources(&Path, Out);
		} else if Path.extension().and_then(|Extension| Extension.to_str())
			== Some("ts")
		{
			Out.push(Path);
		}
	}
}

/// Digest of Wind's compiled IPC tables: the Rest tree marker keys on it so a
/// channel-registry change rebuilds the tree.
fn Wind_IPC_Digest(Root:&std::path::Path) -> String {
	let mut Hasher = std::collections::hash_map::DefaultHasher::new();

	let IPC = Root.join("Element/Wind/Target/IPC");

	let mut Names:Vec<std::ffi::OsString> = std::fs::read_dir(&IPC)
		.map(|Each| {
			Each.filter_map(|Entry| Entry.ok().map(|E| E.file_name())).collect()
		})
		.unwrap_or_default();

	Names.sort();

	for Name in Names {
		if let Ok(Bytes) = std::fs::read(IPC.join(&Name)) {
			std::hash::Hash::hash(&Bytes, &mut Hasher);
		}
	}

	format!("{:016x}", std::hash::Hasher::finish(&Hasher))
}

/// The producer side of the `Rest/Tree` junction: the one place that knows how
/// the tree is made.
///
/// The profile environment is the producer's input: every pair is passed to
/// `Rest server`, so the tree closed through the seam is the one the profile
/// asked for (`Prepare()` forwards the resolved environment).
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
	let mut EnvironmentVariables = EnvironmentVariables.clone();

	// The command this profile kind runs.
	let BuildCommand =
		crate::Configuration::Profile::CLI::Command(Name, Config);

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

	let SeamCwd = std::env::current_dir().map_err(|Cause| {
		Enum::Refused(format!("No working directory: {}", Cause))
	})?;

	// Resolve the one plan row again against the merged environment so the
	// bundle step and the Tauri/Sky children use the same mode and variant the
	// Build command published as LandBundle*.
	let Route = crate::Build::Route::For_Profile(&SeamCwd, Name)?;

	let Decision = crate::Build::Decision::Resolve(
		Name,
		Route.as_ref(),
		&EnvironmentVariables,
	)?;

	let Release = Decision.Release || !IsDebug;

	let RestBinary = Constructive::Binary::Fn("Rest", &SeamCwd, Release);

	if Decision.Mode == "bundled" {
		let Handoff = crate::Build::Bundle::Ensure(
			&SeamCwd,
			&Decision,
			&mut EnvironmentVariables,
			&RestBinary,
			Release,
		)?;

		println!(
			"Bundle: {} mode={} variant={} manifest={}",
			Handoff.Build_Id,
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

			MaintainArgs.push("--bundles".to_string());

			MaintainArgs.push(Bundle.to_string());
		},

		false => {},
	}

	MaintainArgs.extend(BuildArgs.iter().cloned());

	// Tauri reads `tauri.conf.json` before `Build.rs` rewrites it. Pass the
	// effective tier-dependent shape on the command line so the bundler and
	// the build script cannot disagree about the asset layout. `Run::CLI`
	// passes the same override to `pnpm tauri dev`.
	match IsTauri {
		true => {
			// R24: a failed override resolution must refuse the build, never
			// silently omit `--config` and let the bundler read a stale
			// `tauri.conf.json` while the build script rewrites it.
			let Override = TauriConfigOverride(&EnvironmentVariables)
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

	Publish_Environment(&SeamCwd, &mut EnvironmentVariables);

	// The Tauri `beforeBuildCommand` runs turbo's `prepublishOnly` for Sky
	// only; Cocoon is not a Sky dependency, so its bootstrap bundle must be
	// produced here before Tauri packages the `Cocoon/` resources.
	Compile_Cocoon(&SeamCwd, &EnvironmentVariables, !IsDebug)?;

	// The path to the Maintain binary: absolute, profile-ordered.
	let MaintainBinary =
		Constructive::Binary::Fn("Maintain", &SeamCwd, !IsDebug);

	// The store binary the Sky build polls and publishes with: the same
	// profile-ordered rule, so the build and its store step cannot disagree.
	let StoreBinary = Constructive::Binary::Fn("Store", &SeamCwd, !IsDebug);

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
	let SeamPath = match crate::Runtime::Shell::Present() {
		true => Some(crate::Runtime::Shell::Path(&[])),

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
	// frontend from `Sky/Target` and the Rest tree. Tauri's own
	// `beforeBuildCommand` rebuilds Sky/Target atomically, while this private
	// copy remains available for validation and embedding.
	if IsTauri {
		println!("\nPreparing Sky pages and embedded frontend...");

		let SkyArgs = [
			"run",
			"prepublishOnly",
			"--filter=@codeeditorland/sky",
			"--force",
		];

		let SkyCode = Stream::Fn("pnpm", &SkyArgs, &SeamCwd, &SeamEnvironment)
			.map_err(|Cause| {
				Enum::Command(format!("Failed to build Sky pages: {Cause}"))
			})?;

		if SkyCode != 0 {
			return Err(Enum::Command(format!(
				"Sky pages build failed with exit code: {SkyCode}"
			)));
		}

		crate::Build::Mountain::Prepare_Frontend(&SeamCwd).map_err(
			|Cause| Enum::Refused(format!("frontend preparation: {Cause}")),
		)?;

		Stage_Sidecar(&SeamCwd, &EnvironmentVariables)?;
	}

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

/// Stage the selected Node.js sidecar under `Element/Mountain/Binary` for
/// Tauri's `bundle.externalBin` (`Binary/node`). The staged name carries the
/// target triple and the host executable suffix, matching what Tauri's
/// resource resolver probes before Cargo compiles Mountain.
fn Stage_Sidecar(
	Root:&std::path::Path,

	Environment:&HashMap<String, String>,
) -> Type<()> {
	let Version = Environment
		.get("NODE_VERSION")
		.map(|Each| Each.trim())
		.filter(|Each| !Each.is_empty())
		.ok_or_else(|| {
			Enum::Refused(
				"NODE_VERSION is not set; cannot stage the Node sidecar"
					.to_string(),
			)
		})?;

	let Triple = crate::Build::Target::Detect::Fn().map_err(|Cause| {
		Enum::Refused(format!("cannot detect target triple: {Cause}"))
	})?;

	let Source = Root
		.join("Element/SideCar")
		.join(&Triple)
		.join("NODE")
		.join(Version)
		.join(if cfg!(windows) { "node.exe" } else { "bin/node" });

	if !Source.is_file() {
		return Err(Enum::Refused(format!(
			"Node sidecar {Version} is not provisioned at {}; populate \
			 Element/SideCar/{Triple}/NODE/{Version} before building",
			Source.display()
		)));
	}

	let Directory = Root.join("Element/Mountain/Binary");

	std::fs::create_dir_all(&Directory).map_err(|Cause| {
		Enum::Refused(format!(
			"cannot create sidecar staging directory {}: {Cause}",
			Directory.display()
		))
	})?;

	let Destination = Directory
		.join(format!("node-{Triple}{}", std::env::consts::EXE_SUFFIX));

	// `tauri-build` removes the destination sidecar with `unwrap()` before
	// copying the staged one. Clear any stale workspace-target copy here so a
	// rebuild (or a briefly locked previous artifact) reports a clear error
	// instead of panicking inside the build script.
	for Tier in ["debug", "release"] {
		let Stale = Root
			.join("Target")
			.join(Tier)
			.join(format!("node{}", std::env::consts::EXE_SUFFIX));

		if Stale.is_file() {
			std::fs::remove_file(&Stale).map_err(|Cause| {
				Enum::Refused(format!(
					"cannot remove stale bundled sidecar {}: {Cause}",
					Stale.display()
				))
			})?;
		}
	}

	std::fs::copy(&Source, &Destination).map_err(|Cause| {
		Enum::Refused(format!(
			"cannot stage Node sidecar {} to {}: {Cause}",
			Source.display(),
			Destination.display()
		))
	})?;

	#[cfg(not(target_os = "windows"))]
	{
		use std::os::unix::fs::PermissionsExt;

		let mut Permission = std::fs::metadata(&Destination)
			.map_err(|Cause| {
				Enum::Refused(format!(
					"cannot read staged sidecar {}: {Cause}",
					Destination.display()
				))
			})?
			.permissions();

		Permission.set_mode(0o755);

		std::fs::set_permissions(&Destination, Permission).map_err(
			|Cause| {
				Enum::Refused(format!(
					"cannot mark staged sidecar executable {}: {Cause}",
					Destination.display()
				))
			},
		)?;
	}

	println!("Staged Node sidecar {Version} -> {}", Destination.display());

	Ok(())
}

/// The tier-dependent Tauri configuration shape, resolved before the CLI
/// starts: `TierSchemeAssets` selects the host (`Tauri` on disk, `Tauri-Embed`
/// embedded) whose `Host` and `Host_Entry` records give `frontendDist` and
/// the resource map. The `Server` product selects `Tauri-Server`, which
/// places the node server tree and embeds no frontend (its `FrontendDist` is
/// the server URL).
///
/// The override is the single effective host shape for both `Maintain Build`
/// and `Maintain Run` (`Run::CLI::Execute` and `Run::Process::Orchestrate`
/// call this with the same route environment). `tauri.conf.prod.json` is not
/// selected: the tracked
/// `tauri.conf.json` remains the base config and this override supplies the
/// release/dev `frontendDist` and resource map.
///
/// # Errors
///
/// Returns a refusal message when the working directory, the product
/// environment, or the `Host`/`Host_Entry` store reads fail, or when the
/// selected host row is absent. The caller refuses the build or run instead
/// of silently dropping `--config`.
pub(crate) fn TauriConfigOverride(
	Environment:&HashMap<String, String>,
) -> Result<String, String> {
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

	let Resolved = crate::Codegen::Product::Environment::WithProduction(
		&Cwd,
		NodeEnv == "production"
			|| ProfileName.contains("release")
			|| ProfileName.contains("Release"),
	)
	.map_err(|Cause| {
		format!("TauriConfigOverride: product environment: {Cause}")
	})?;

	let TierSchemeAssets = M!(Environment
		|> Key("TierSchemeAssets")
		|> Clone
		|> Or_Else(|| M!(Resolved |> Key("TierSchemeAssets") |> Clone))
		|> Or(String::from("Embedded")));

	let Variant = M!(Environment
		|> Key("Variant")
		|> Clone
		|> Or_Else(|| M!(Resolved |> Key("Variant") |> Clone))
		|> Default);

	let Product = M!(Environment
		|> Key("Product")
		|> Clone
		|> Or_Else(|| M!(Resolved |> Key("Product") |> Clone))
		|> Default);

	let LandPreset = M!(Environment
		|> Key("LandPreset")
		|> Clone
		|> Or_Else(|| M!(Resolved |> Key("LandPreset") |> Clone))
		|> Default);

	let mut Merged:bbtree::unsync::BBTreeMap<String, String> =
		Default::default();

	let _ = Merged.insert(String::from("TierSchemeAssets"), TierSchemeAssets);

	let _ = Merged.insert(String::from("Variant"), Variant);

	let _ = Merged.insert(String::from("Product"), Product);

	let _ = Merged.insert(String::from("LandPreset"), LandPreset);

	let BinaryName = Compositional::Environment::Binary_Name(
		&Cwd.join("Element/Mountain/Cargo.toml"),
	)
	.unwrap_or_else(|| String::from("Mountain"));

	let WorkbenchRoute = crate::Build::Host::Workbench_Route(&BinaryName);

	let Resolution = crate::Build::Host::Resolve(&Merged, &WorkbenchRoute)
		.map_err(|Cause| format!("TauriConfigOverride: {Cause}"))?;

	let mut Resources = serde_json::Map::new();

	for (Key, To) in Resolution.Resources {
		Resources.insert(Key, serde_json::Value::String(To));
	}

	let Config = serde_json::json!({
		"build": { "frontendDist": Resolution.FrontendDist },
		"bundle": { "resources": serde_json::Value::Object(Resources) },
	});

	Ok(Config.to_string())
}

/// List the route profiles the single Route record declares and the
/// configuration does not name (`debug-server`, `production-server`, ...).
fn Route_Profiles(Config:&Configuration::Struct) -> Type<()> {
	let LandRoot = crate::Runtime::Root::Fn()?;

	let Rows = crate::Build::Route::All_Profiles(&LandRoot)?;

	let Extra:Vec<_> = Rows
		.iter()
		.filter(|Each| !Config.Profiles.contains_key(&Each.Profile))
		.collect();

	if Extra.is_empty() {
		return Ok(());
	}

	println!(
		"\nRoute Profiles (single Route record, not in .vscode/land-config.json):"
	);

	println!();

	for Row in Extra {
		println!(
			"  {:<24} - preset {} (route {}, variant {})",
			Row.Profile, Row.Preset, Row.LandRoute, Row.Variant
		);
	}

	Ok(())
}

/// Show a route profile the configuration does not declare: its preset row and
/// the env pairs the build receives.
fn Route_Show(Name:&str, Cause:&Enum) -> Type<()> {
	let LandRoot = crate::Runtime::Root::Fn()?;

	let Some(Row) = crate::Build::Route::For_Profile(&LandRoot, Name)? else {
		return Err(Enum::Refused(Cause.to_string()));
	};

	println!("\nProfile:: {}", Name.green());

	println!("{}\n", "=".repeat(50));

	println!(
		"Description: Route profile for preset {} (single Route record)",
		Row.Preset
	);

	println!("\nRoute:");

	println!("  {}", crate::Build::Route::Summary(&Row));

	println!("\nEnvironment:");

	for (Key, Value) in crate::Build::Route::Env_Pairs(&Row) {
		println!("  {Key} = {Value}");
	}

	Ok(())
}
