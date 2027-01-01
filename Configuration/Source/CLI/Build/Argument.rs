//! # CLI::Build::Argument: the build command's argument set
//!
//! ## Contract
//!
//! - `BuildArgumentRow`: clap parser for a configuration-driven build:
//!   subcommand, profile, configuration path, global overrides (`Workbench`,
//!   `NodeVersion`, `Environment`, `Dependency`, repeatable `Env`), `DryRun`,
//!   `Verbose`, `MergeEnvironment`, the opt-in upstream-test axis (`Test`,
//!   `TestRoots`), the opt-in package axis (`Package`, `PackageRoot`,
//!   `BuiltRoot`, `ExePath`) and passthrough `BuildArgs`.

/// The argument set of one configuration-driven build.
#[derive(Parser, Debug, Clone)]
#[command(
	name = "Build",
	author,
	version,
	about = "Land build system: configuration-driven builds",
	long_about = concat!(
		"A configuration-driven build system that triggers builds ",
		"through Cargo instead of shell scripts. Reads the ",
		"configuration from .vscode/land-config.json and supports ",
		"multiple build profiles."
	)
)]
pub struct BuildArgumentRow {
	/// The build subcommand, or the profile shortcut when it is omitted.
	#[command(subcommand)]
	pub Command: Option<BuildVerbEnum>,

	/// The build profile to use.
	#[arg(long = "Profile", short = 'p', value_parser = Profile::Fn, alias = "profile")]
	pub Profile: Option<String>,

	/// The configuration file the build reads.
	#[arg(long = "Config", short = 'c', global = true, alias = "config")]
	pub Config: Option<std::path::PathBuf>,

	/// Build one shell variant by name, resolving its workbench entry and
	/// tier set at build time.
	#[arg(long = "Variant", global = true, alias = "variant")]
	pub Variant: Option<String>,

	/// Select flavor overlays (`RustOnly`, `NodeFirst`, `Full`, `Bundled`,
	/// `Reactor`), joined by `+`; mutually exclusive overlays are rejected.
	#[arg(long = "Flavor", global = true, alias = "flavor")]
	pub Flavor: Option<String>,

	/// Override the workbench type.
	#[arg(long = "Workbench", short = 'w', global = true, alias = "workbench")]
	pub Workbench: Option<String>,

	/// Override the Node.js version.
	#[arg(long = "NodeVersion", short = 'n', global = true, aliases = ["nodeversion", "node-version"])]
	pub NodeVersion: Option<String>,

	/// Override the Node.js environment.
	#[arg(
		long = "Environment",
		short = 'e',
		global = true,
		alias = "environment"
	)]
	pub Environment: Option<String>,

	/// Override the dependency source.
	#[arg(
		long = "Dependency",
		short = 'd',
		global = true,
		alias = "dependency"
	)]
	pub Dependency: Option<String>,

	/// Override environment variables as `KEY=VALUE`; repeatable.
	#[arg(
		long = "Env",
		value_parser = KeyValue::Fn::<String, String>,
		global = true,
		action = clap::ArgAction::Append,
		alias = "env"
	)]
	pub EnvironmentOverride: Vec<(String, String)>,

	/// Print the resolved configuration and build nothing.
	#[arg(long = "DryRun", global = true, aliases = ["dryrun", "dry-run"])]
	pub DryRun: bool,

	/// Print every resolved value.
	#[arg(long = "Verbose", short = 'v', global = true, alias = "verbose")]
	pub Verbose: bool,

	/// Merge the shell environment with the profile environment.
	#[arg(long = "MergeEnv", default_value = "true", global = true, aliases = ["mergeenv", "merge-env"])]
	pub MergeEnvironment: bool,

	/// Build the opt-in upstream-test artifact: publish `LandTestMode=1` and
	/// the selected roots through `Environment::Test_Build`. Refused unless
	/// Maintain was built with the `TestStage` feature and never allowed for
	/// release/production profiles.
	#[arg(long = "Test", global = true, alias = "test")]
	pub Test: bool,

	/// Upstream test roots for `--Test`: `all`, `unit`, or a comma-separated
	/// list such as `vs/base/test/common,vs/editor/test/common`. Requires
	/// `--Test`.
	#[arg(long = "TestRoots", global = true, aliases = ["testroots", "test-roots"])]
	pub TestRoots: Option<String>,

	/// Arguments passed through to the build command.
	#[arg(last = true)]
	pub BuildArgs: Vec<String>,

	/// Materialize and verify the portable package after the build stages
	/// finish (`Build::Package::Stage::Stage_Package`).
	#[arg(long = "Package", global = true, alias = "package")]
	pub Package: bool,

	/// The explicit package root; defaults to
	/// `<BuiltRoot>/<Host>/<Plan.Staging>`.
	#[arg(long = "PackageRoot", global = true, alias = "packageroot")]
	pub PackageRoot: Option<std::path::PathBuf>,

	/// The built-packages root; defaults to `<LandRoot>/built`.
	#[arg(long = "BuiltRoot", global = true, alias = "builtroot")]
	pub BuiltRoot: Option<std::path::PathBuf>,

	/// Override the packaged executable with an explicit path; requires
	/// `--Package`.
	#[arg(long = "ExePath", global = true, alias = "exepath")]
	pub ExePath: Option<std::path::PathBuf>,
}

#[cfg(test)]
mod Tests {
	use clap::Parser;

	use super::BuildArgumentRow;

	#[test]
	fn Test_Flags_Parse_On_The_Build_Shortcut() {
		let Parsed = BuildArgumentRow::try_parse_from([
			"maintain",
			"--Profile",
			"debug-bundled",
			"--Test",
			"--TestRoots",
			"all",
		])
		.expect("parse --Test");

		assert!(Parsed.Test);

		assert_eq!(Parsed.TestRoots.as_deref(), Some("all"));

		let Product = BuildArgumentRow::try_parse_from([
			"maintain",
			"--Profile",
			"debug-bundled",
		])
		.expect("parse product");

		assert!(!Product.Test);

		assert!(Product.TestRoots.is_none());

		assert!(!Product.Package);

		let Packaged = BuildArgumentRow::try_parse_from([
			"maintain",
			"--Profile",
			"debug-bundled",
			"--Package",
			"--PackageRoot",
			"built/pkg",
			"--ExePath",
			"Target/debug/Mountain.exe",
		])
		.expect("parse --Package");

		assert!(Packaged.Package);

		assert_eq!(
			Packaged.PackageRoot.as_deref(),
			Some(std::path::Path::new("built/pkg"))
		);

		assert_eq!(
			Packaged.ExePath.as_deref(),
			Some(std::path::Path::new("Target/debug/Mountain.exe"))
		);
	}
}

use clap::Parser;
use ::ConfigurationCore::Parse::{KeyValue, Profile};

use super::Verb::BuildVerbEnum;
