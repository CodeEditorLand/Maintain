//! Maintain binary entry point
//!
//! This is the sole entry point for the Maintain orchestrator. It owns CLI
//! dispatch (policy / scopes / repository / update / run / build /
//! eliminate / legacy), so target holds only the orchestration and
//! maintenance modules and cannot drift from the binary's argument
//! handling.

#![allow(non_snake_case)]

use std::path::Path;

use clap::{Parser, Subcommand};
use Maintain::{Build, Eliminate, Function, Interface, Run};

/// The maintenance verbs, one command seam at a time.
#[derive(Parser, Debug)]
#[command(
	name = "Maintain",
	about = "Land maintenance: the policy, the repositories and the manifests"
)]
struct Maintenance {
	#[command(subcommand)]
	Verb:Option<Verb>,
}

/// The maintenance verbs this binary understands.
#[derive(Subcommand, Debug)]
enum Verb {
	/// Print the resolved policy: mode, scope roots and chain length.
	Policy,

	/// List every manifest the policy lets the update pass see.
	Scopes,

	/// Inspect or repair the git repositories of the tree.
	Repository {
		/// The repository operation to run.
		#[arg(value_enum)]
		Operation:Interface::Git::Verb::Verb,

		/// Print the plan and change nothing.
		#[arg(long = "dry-run")]
		DryRun:bool,
	},

	/// Plan, apply or inspect the dependency update of the tree.
	Update {
		/// The update operation to run, or `apply` when it is omitted.
		#[arg(value_enum)]
		Operation:Option<Interface::Update::Verb::Verb>,

		/// Which authority wins when the manifests disagree.
		#[arg(long = "mode", value_enum)]
		Mode:Option<Interface::Policy::Mode::Mode>,

		/// Which ecosystem the plan covers, or all of them.
		#[arg(long = "ecosystem", value_enum)]
		Ecosystem:Option<Interface::Manifest::Kind::Kind>,

		/// Print the plan and change nothing.
		#[arg(long = "dry-run")]
		DryRun:bool,

		/// Let the plan write inside the vendored fork roots.
		#[arg(long = "dangerous")]
		Dangerous:bool,

		/// Install every tool the inventory names and this tree lacks.
		#[arg(long = "install")]
		Install:bool,
	},

	/// Format the tree: line endings, Markdown tables and four programs.
	Format {
		/// The passes to run, or every pass when it is omitted.
		#[arg(long = "only", value_enum, value_delimiter = ',')]
		Only:Option<Vec<Interface::Format::Kind::Kind>>,

		/// Print the per-pass target counts and change nothing.
		#[arg(long = "dry-run")]
		DryRun:bool,
	},

	/// Run one code generator over the tree.
	Codegen {
		/// The generator to run.
		#[arg(value_enum)]
		Operation:Interface::Codegen::Verb::Verb,

		/// Print what the generator would write and change nothing.
		#[arg(long = "dry-run")]
		DryRun:bool,
	},

	/// Run one environment or release script over the tree.
	Script {
		/// The script to run.
		#[arg(value_enum)]
		Operation:Interface::Script::Verb::Verb,

		/// The `profile` action to run, or `list` when it is omitted.
		#[arg(value_enum)]
		Action:Option<Interface::Script::Action::Action>,

		/// The profile name `show` and `validate` read.
		#[arg(long = "name")]
		Name:Option<String>,

		/// The event `capture` records.
		#[arg(long = "event")]
		Event:Option<String>,

		/// One `key=value` property `capture` records; repeatable.
		#[arg(long = "property", value_name = "KEY=VALUE")]
		Property:Vec<String>,

		/// Print what the script would do and change nothing.
		#[arg(long = "dry-run")]
		DryRun:bool,
	},

	/// Plan or write a release: the version, its crates and its notes.
	Release {
		/// The version to write into every manifest that states one.
		#[arg(long = "version")]
		Version:String,

		/// The revision the changelog starts after.
		#[arg(long = "from")]
		From:Option<String>,

		/// The revision the changelog ends at, or `HEAD`.
		#[arg(long = "to")]
		To:Option<String>,

		/// Print the plan and change nothing.
		#[arg(long = "dry-run")]
		DryRun:bool,

		/// Write the version into every manifest that declares one.
		#[arg(long = "apply")]
		Apply:bool,
	},

	/// Print the branch state every integration decision reads.
	Integration {
		/// Ask for a merge: refused, because merges stay the owner's.
		#[arg(long = "apply")]
		Apply:bool,
	},

	/// List every crate and package with its name and version.
	List,

	/// Run the crate's tests, or check it, through cargo.
	Test {
		/// Run `cargo check` instead of `cargo test`.
		#[arg(long = "check")]
		Check:bool,

		/// Print the command and run nothing.
		#[arg(long = "dry-run")]
		DryRun:bool,
	},

	/// Copy one tree into another, and only the files that differ.
	Transfer {
		/// The tree to copy from.
		#[arg(long = "source")]
		Source:String,

		/// The tree to copy into.
		#[arg(long = "destination")]
		Destination:String,

		/// Print the plan and change nothing.
		#[arg(long = "dry-run")]
		DryRun:bool,

		/// Copy the files whose bytes differ.
		#[arg(long = "apply")]
		Apply:bool,
	},

	/// Print the resolved policy, the repositories and the manifests.
	Debug,
}

/// Resolve the policy and print its one-line summary.
fn policy() -> Result<(), String> {
	let LandRoot =
		Function::Root::Fn().map_err(|Cause| Cause.to_string())?;

	let Resolved = Function::Policy::Load(&LandRoot)
		.map_err(|Cause| Cause.to_string())?;

	println!("{}", Function::Describe::Fn(&Resolved));

	Ok(())
}

/// Resolve the policy and print every manifest it lets the pass see.
fn scopes() -> Result<(), String> {
	let LandRoot =
		Function::Root::Fn().map_err(|Cause| Cause.to_string())?;

	let Resolved = Function::Policy::Load(&LandRoot)
		.map_err(|Cause| Cause.to_string())?;

	Function::Scope::Show(&LandRoot, &Resolved, None)
		.map_err(|Cause| Cause.to_string())
}

/// Resolve the root and run one repository operation over the tree.
fn repository(
	Operation:Interface::Git::Verb::Verb,
	DryRun:bool,
) -> Result<(), String> {
	let LandRoot =
		Function::Root::Fn().map_err(|Cause| Cause.to_string())?;

	Function::Git::Run::Fn(&LandRoot, Operation, DryRun)
		.map_err(|Cause| Cause.to_string())
}

/// Plan, apply or inspect the dependency update of the tree.
fn update(
	Operation:Option<Interface::Update::Verb::Verb>,
	Mode:Option<Interface::Policy::Mode::Mode>,
	Ecosystem:Option<Interface::Manifest::Kind::Kind>,
	DryRun:bool,
	Dangerous:bool,
	Install:bool,
) -> Result<(), String> {
	let LandRoot =
		Function::Root::Fn().map_err(|Cause| Cause.to_string())?;

	let mut Resolved = Function::Policy::Load(&LandRoot)
		.map_err(|Cause| Cause.to_string())?;

	match Mode {
		Some(Chosen) => Resolved.Mode = Chosen,

		None => {}
	}

	if Dangerous {
		Resolved.Dangerous.Dependents = true;
	}

	let Operation = match Operation {
		Some(Chosen) => Chosen,

		None => Interface::Update::Verb::Verb::Apply,
	};

	Function::Update::Run::Fn(
		&LandRoot,
		&Resolved,
		Operation,
		Ecosystem,
		DryRun,
		Install,
	)
	.map_err(|Cause| Cause.to_string())
}

/// Format the tree, or print what the pass would cover.
fn format(
	Only:Option<Vec<Interface::Format::Kind::Kind>>,
	DryRun:bool,
) -> Result<(), String> {
	let LandRoot =
		Function::Root::Fn().map_err(|Cause| Cause.to_string())?;

	Function::Format::Run::Fn(&LandRoot, Only, DryRun)
		.map_err(|Cause| Cause.to_string())
}

/// Run one code generator over the tree.
fn codegen(
	Operation:Interface::Codegen::Verb::Verb,
	DryRun:bool,
) -> Result<(), String> {
	let LandRoot =
		Function::Root::Fn().map_err(|Cause| Cause.to_string())?;

	Function::Codegen::Run::Fn(&LandRoot, Operation, DryRun)
		.map_err(|Cause| Cause.to_string())
}

/// Run one environment or release script over the tree.
fn script(
	Operation:Interface::Script::Verb::Verb,
	Action:Option<Interface::Script::Action::Action>,
	Name:Option<String>,
	Event:Option<String>,
	Property:Vec<String>,
	DryRun:bool,
) -> Result<(), String> {
	let LandRoot =
		Function::Root::Fn().map_err(|Cause| Cause.to_string())?;

	Function::Script::Run::Fn(
		&LandRoot,
		Operation,
		Action,
		Name.as_deref(),
		Event.as_deref(),
		&Property,
		DryRun,
	)
	.map_err(|Cause| Cause.to_string())
}

/// Plan or write one release over the tree.
fn release(
	Version:String,
	From:Option<String>,
	To:Option<String>,
	DryRun:bool,
	Apply:bool,
) -> Result<(), String> {
	let LandRoot =
		Function::Root::Fn().map_err(|Cause| Cause.to_string())?;

	Function::Release::Plan::Fn(
		&LandRoot,
		&Version,
		From.as_deref(),
		To.as_deref(),
		DryRun,
		Apply,
	)
	.map_err(|Cause| Cause.to_string())
}

/// Print the branch state of every repository in the tree.
fn integration(Apply:bool) -> Result<(), String> {
	let LandRoot =
		Function::Root::Fn().map_err(|Cause| Cause.to_string())?;

	Function::Integration::Plan::Fn(&LandRoot, Apply)
		.map_err(|Cause| Cause.to_string())
}

/// Print the inventory of every manifest the policy lets see.
fn list() -> Result<(), String> {
	let LandRoot =
		Function::Root::Fn().map_err(|Cause| Cause.to_string())?;

	let Resolved = Function::Policy::Load(&LandRoot)
		.map_err(|Cause| Cause.to_string())?;

	Function::List::Manifests::Fn(&LandRoot, &Resolved)
		.map_err(|Cause| Cause.to_string())
}

/// Run the crate's tests, or check it, through cargo.
fn test(Check:bool, DryRun:bool) -> Result<(), String> {
	let LandRoot =
		Function::Root::Fn().map_err(|Cause| Cause.to_string())?;

	Function::Test::Run::Fn(&LandRoot, Check, DryRun)
		.map_err(|Cause| Cause.to_string())
}

/// Copy one tree into another, and only the files that differ.
fn transfer(
	Source:String,
	Destination:String,
	DryRun:bool,
	Apply:bool,
) -> Result<(), String> {
	Function::Transfer::Copy::Fn(
		Path::new(&Source),
		Path::new(&Destination),
		DryRun,
		Apply,
	)
	.map_err(|Cause| Cause.to_string())
}

/// Print the resolved policy, the repositories and the manifests.
fn debug() -> Result<(), String> {
	let LandRoot =
		Function::Root::Fn().map_err(|Cause| Cause.to_string())?;

	Function::Debug::Dump::Fn(&LandRoot)
		.map_err(|Cause| Cause.to_string())
}

/// The primary dispatch routine for the Maintain Orchestrator binary.
///
/// Supports three modes:
///
/// ## Mode 1: Run Mode (`--run` flag)
///
/// ```bash
/// cargo run --bin Maintain -- --run --profile debug-mountain
/// cargo run --bin Maintain -- --run --list-profiles
/// ```
///
/// ## Mode 2: Build Mode (default or `build` subcommand)
///
/// ```bash
/// cargo run --bin Maintain -- --profile debug-mountain
/// cargo run --bin Maintain -- --list-profiles
/// ```
///
/// ## Mode 3: Legacy Mode (environment variable based)
///
/// ```bash
/// ./Target/release/Maintain -- pnpm tauri build --debug
/// ./Target/release/Maintain -- pnpm tauri dev
/// ```
fn dispatch() {
	use std::env;

	// Collect all arguments
	let mut args:Vec<String> = env::args().collect();

	// Determine the mode based on arguments:
	// - Run mode: --run/-r flag, --dev flag, or 'run' subcommand
	// - Build mode: Direct flags like --list-profiles, --profile,
	//   --show-profile, or 'build' subcommand
	// - Legacy mode: -- followed by a build command (like pnpm, cargo, npm)
	// - No args: Show help

	if args.len() == 1 {
		// No arguments - show build help (default)
		let _ = Build::CLI::CLI::CLI::try_parse();

		return;
	}

	// Check if first arg after binary is a run-specific flag or subcommand
	let first_arg = args.get(1).map(|s| s.as_str()).unwrap_or("");

	// The maintenance verbs own their parser: one branch per verb.
	if first_arg == "policy"
		|| first_arg == "repository"
		|| first_arg == "scopes"
		|| first_arg == "update"
		|| first_arg == "format"
		|| first_arg == "codegen"
		|| first_arg == "script"
		|| first_arg == "release"
		|| first_arg == "integration"
		|| first_arg == "list"
		|| first_arg == "test"
		|| first_arg == "transfer"
		|| first_arg == "debug"
	{
		match Maintenance::try_parse_from(&args) {
			Ok(Parsed) => {
				let Outcome = match Parsed.Verb {
					Some(Verb::Policy) => policy(),

					Some(Verb::Scopes) => scopes(),

					Some(Verb::Repository {
						Operation,
						DryRun,
					}) => repository(Operation, DryRun),

					Some(Verb::Update {
						Operation,
						Mode,
						Ecosystem,
						DryRun,
						Dangerous,
						Install,
					}) => update(
						Operation,
						Mode,
						Ecosystem,
						DryRun,
						Dangerous,
						Install,
					),

					Some(Verb::Format { Only, DryRun }) => {
						format(Only, DryRun)
					}

					Some(Verb::Codegen { Operation, DryRun }) => {
						codegen(Operation, DryRun)
					}

					Some(Verb::Script {
						Operation,
						Action,
						Name,
						Event,
						Property,
						DryRun,
					}) => script(
						Operation,
						Action,
						Name,
						Event,
						Property,
						DryRun,
					),

					Some(Verb::Release {
						Version,
						From,
						To,
						DryRun,
						Apply,
					}) => release(Version, From, To, DryRun, Apply),

					Some(Verb::Integration { Apply }) => {
						integration(Apply)
					}

					Some(Verb::List) => list(),

					Some(Verb::Test { Check, DryRun }) => {
						test(Check, DryRun)
					}

					Some(Verb::Transfer {
						Source,
						Destination,
						DryRun,
						Apply,
					}) => transfer(Source, Destination, DryRun, Apply),

					Some(Verb::Debug) => debug(),

					None => Ok(()),
				};

				if let Err(Cause) = Outcome {
					eprintln!("Error: {}", Cause);

					std::process::exit(1);
				}
			}

			Err(Cause) => {
				Cause.print().expect("Failed to print error");

				std::process::exit(Cause.exit_code());
			}
		}

		return;
	}

	// Check if we're in legacy mode (-- followed by a command)
	let is_legacy_mode = first_arg == "--";

	// Check for eliminate mode
	let is_eliminate_mode =
		first_arg == "eliminate" || first_arg == "--eliminate";

	// Check for run mode indicators
	let is_run_flag =
		first_arg == "--run" || first_arg == "--dev" || first_arg == "-r";

	let is_run_subcommand = first_arg == "run";

	let is_run_mode = is_run_flag || is_run_subcommand;

	// Check for build mode indicators (subcommand or flags)
	let is_build_subcommand = first_arg == "build";

	// CLI flags that indicate we should use the build CLI mode
	let build_cli_flags = [
		"--list-profiles",
		"--show-profile",
		"--validate-profile",
		"--profile",
		"--dry-run",
		"--help",
		"-h",
		"--version",
		"-V",
		"list-profiles",
		"show-profile",
		"validate-profile",
		"resolve",
	];

	// Check if first arg is a build CLI flag
	let is_build_cli_mode = if !is_run_mode
		&& !is_legacy_mode
		&& !is_build_subcommand
		&& !is_eliminate_mode
	{
		build_cli_flags.iter().any(|flag| {
			first_arg == *flag || first_arg.starts_with(&format!("{}=", flag))
		}) || (!first_arg.starts_with('-') && !is_build_subcommand)
	} else {
		false
	};

	if is_run_mode {
		// Strip the --run/--dev/-r flag or 'run' subcommand before passing to
		// Run CLI This allows Run::CLI to parse the remaining arguments
		// correctly
		if is_run_flag {
			// Remove the flag (and its position) from args
			args.remove(1);
		} else if is_run_subcommand {
			// Replace 'run' subcommand with arguments that Run CLI expects
			args.remove(1);
		}

		// Use Run mode (development workflow)
		// Use try_parse_from with our modified args, not try_parse() which
		// reads from env::args()
		match Run::CLI::CLI::CLI::try_parse_from(args) {
			Ok(cli) => {
				if let Err(e) = cli.execute() {
					eprintln!("Error: {}", e);

					std::process::exit(1);
				}
			},

			Err(e) => {
				// If parsing fails, it might be a --help or --version request
				// or invalid arguments - let clap handle it
				e.print().expect("Failed to print error");

				std::process::exit(e.exit_code());
			},
		}
	} else if is_build_subcommand {
		// Handle 'build' subcommand - strip it and pass to Build CLI
		args.remove(1);

		// Use try_parse_from with our modified args
		match Build::CLI::CLI::CLI::try_parse_from(args) {
			Ok(cli) => {
				if let Err(e) = cli.execute() {
					eprintln!("Error: {}", e);

					std::process::exit(1);
				}
			},

			Err(e) => {
				e.print().expect("Failed to print error");

				std::process::exit(e.exit_code());
			},
		}
	} else if is_build_cli_mode {
		// Use Build CLI mode (configuration based)
		match Build::CLI::CLI::CLI::try_parse() {
			Ok(cli) => {
				if let Err(e) = cli.execute() {
					eprintln!("Error: {}", e);

					std::process::exit(1);
				}
			},

			Err(e) => {
				// If parsing fails, it might be a --help or --version request
				// or invalid arguments - let clap handle it
				e.print().expect("Failed to print error");

				std::process::exit(e.exit_code());
			},
		}
	} else if is_eliminate_mode {
		// Inline single-use Rust let-bindings across a file or directory tree.
		args.remove(1);

		match Eliminate::CLI::CLI::try_parse_from(args) {
			Ok(CLI) => {
				if let Err(E) = CLI.execute() {
					eprintln!("Error: {}", E);

					std::process::exit(1);
				}
			},

			Err(E) => {
				E.print().expect("Failed to print error");

				std::process::exit(E.exit_code());
			},
		}
	} else {
		// Use legacy build mode (environment variable based)
		// This handles: ./Maintain -- pnpm tauri build
		Build::Fn::Fn();
	}
}

fn main() { dispatch(); }
