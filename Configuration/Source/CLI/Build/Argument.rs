//! # CLI::Build::Argument: the build command's argument set
//!
//! ## Contract
//!
//! - `BuildArgumentRow`: clap parser for a configuration-driven build:
//!   subcommand, profile, configuration path, global overrides (`Workbench`,
//!   `NodeVersion`, `Environment`, `Dependency`, repeatable `Env`), `DryRun`,
//!   `Verbose`, `MergeEnvironment`, the opt-in upstream-test axis (`Test`,
//!   `TestRoots`), the opt-in package axis (`Package`, `PackageRoot`,
//!   `BuiltRoot`, `ExePath`) and passthrough `BuildArgs`. The shared root
//!   flags come from `Configuration::Profile::CLI::Shared_Arguments`; this
//!   parser lists only its unique fields.
//! - `MUST` preserve every shared flag, alias, default and help text through
//!   the shared `Shared_Argument_Row!` owner.

Shared_Argument_Row! {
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
		command: BuildVerbEnum,
		command_doc: "The build subcommand, or the profile shortcut when it is omitted.",
		profile_doc: "The build profile to use.",
		config_doc: "The configuration file the build reads.",
		dry_run_doc: "Print the resolved configuration and build nothing.",
		after_config: {
			/// Build one shell variant by name, resolving its workbench entry and
			/// tier set at build time.
			#[arg(long = "Variant", global = true, alias = "variant")]
			pub Variant: Option<String>,

			/// Select flavor overlays (`RustOnly`, `NodeFirst`, `Full`, `Bundled`,
			/// `Reactor`), joined by `+`; mutually exclusive overlays are rejected.
			#[arg(long = "Flavor", global = true, alias = "flavor")]
			pub Flavor: Option<String>,
		},
		after_env: {},
		after_shared: {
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
		},
	}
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

use crate::Configuration::Profile::CLI::Shared_Arguments::Shared_Argument_Row;

use super::Verb::BuildVerbEnum;
