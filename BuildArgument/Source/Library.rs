//! # BuildArgument: the environment-driven argument set
//!
//! Classification (Container/Carrier/Ontology): build mechanism descriptor -
//! the clap argument row is a typed input value (Atom), not a Container row.
//!
//! ## Contract
//!
//! - `BuildArgument`: clap `Parser` for every environment-driven build switch;
//!   each switch field has a PascalCase long flag and an environment variable
//!   name, the directory, name and prefix fields have a `Fallback` default, and
//!   `Command` is the required trailing command.
//! - `MUST` every `env` name and long flag keep its shipped literal spelling.
//! - `MUST` `Struct::parse()` is the only reader of the flags and variables.
//! - Refuses a missing required build command when `Command` is absent
//!   (mechanism: clap `required = true` parser error).
//!
//! ## Limits
//!
//! - Does not validate flag or variable values beyond clap's parsing; the
//!   orchestration decides validity.
//! - The directory, name and prefix defaults come from `Fallback`; the compiler
//!   default `Rest` is stated here.
//!
//! Implementation detail: `DirEnvironmentVariable`, `NameEnvironmentVariable`,
//! `PrefixEnvironmentVariable`, `BrowserEnvironmentVariable`,
//! `BundleEnvironmentVariable`, `CompileEnvironmentVariable`,
//! `CleanEnvironmentVariable`, `DebugEnvironmentVariable`,
//! `MountainEnvironmentVariable`, `ElectronEnvironmentVariable`,
//! `CompilerEnvironmentVariable`, `CargoFeaturesEnvironmentVariable`,
//! `DependencyEnvironmentVariable`, `NodeEnvironmentVariable` and
//! `NodeVersionEnvironmentVariable` are the variable names this struct's own
//! attributes read, and no other definition reads them.

/// The environment-driven argument set of one build.

#[allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]
#[derive(Parser, Debug, Clone)]
#[command(
	author,
	version,
	about = "Prepares, builds, and restores project configurations."
)]
pub struct BuildArgument {
	/// The project directory that holds the manifests.
	#[arg(long = "Directory", env = DirEnvironmentVariable, default_value = DirectoryDefault, alias = "directory")]
	pub Directory: String,

	/// The original base name of the project.
	#[arg(long = "Name", env = NameEnvironmentVariable, default_value = NameDefault, alias = "name")]
	pub Name: String,

	/// The reverse-domain prefix of the bundle identifier.
	#[arg(long = "Prefix", env = PrefixEnvironmentVariable, default_value = PrefixDefault, alias = "prefix")]
	pub Prefix: String,

	/// A browser-specific build flavour.
	#[arg(long = "Browser", env = BrowserEnvironmentVariable, alias = "browser")]
	pub Browser: Option<String>,

	/// A bundling-specific build flavour.
	#[arg(long = "Bundle", env = BundleEnvironmentVariable, alias = "bundle")]
	pub Bundle: Option<String>,

	/// A compile-specific build flavour.
	#[arg(long = "Compile", env = CompileEnvironmentVariable, alias = "compile")]
	pub Compile: Option<String>,

	/// A clean-specific build flavour.
	#[arg(long = "Clean", env = CleanEnvironmentVariable, alias = "clean")]
	pub Clean: Option<String>,

	/// A debug-specific build flavour.
	#[arg(long = "Debug", env = DebugEnvironmentVariable, alias = "debug")]
	pub Debug: Option<String>,

	/// The Mountain workbench profile.
	#[arg(long = "Mountain", env = MountainEnvironmentVariable, alias = "mountain")]
	pub Mountain: Option<String>,

	/// The Electron workbench profile.
	#[arg(long = "Electron", env = ElectronEnvironmentVariable, alias = "electron")]
	pub Electron: Option<String>,

	/// The compiler variant. Rest is the default: it compiles a project once
	/// per root in ~6 s for the whole editor tree.
	#[arg(
		long = "Compiler",
		env = CompilerEnvironmentVariable,
		default_value = "Rest",
		alias = "compiler"
	)]
	pub Compiler: Option<String>,

	/// The Cargo features the route profile and tier selection produced.
	#[arg(long = "CargoFeatures", env = CargoFeaturesEnvironmentVariable, aliases = ["cargofeatures", "cargo-features"])]
	pub CargoFeatures: Option<String>,

	/// The Cocoon tier defines the tier selection produced.
	#[arg(long = "CocoonTierDefine", env = CocoonTierDefineEnvironmentVariable, aliases = ["cocoontierdefine", "cocoon-tier-define"])]
	pub CocoonTierDefine: Option<String>,

	/// The dependency source, as `org/repo`, `true`, or free text.
	#[arg(long = "Dependency", env = DependencyEnvironmentVariable, alias = "dependency")]
	pub Dependency: Option<String>,

	/// The Node.js environment.
	#[arg(long = "Environment", env = NodeEnvironmentVariable, alias = "environment")]
	pub Environment: Option<String>,

	/// The Node.js sidecar version to bundle.
	#[arg(long = "NodeVersion", env = NodeVersionEnvironmentVariable, aliases = ["nodeversion", "node-version"])]
	pub NodeVersion: Option<String>,

	/// The build command and its arguments.
	#[arg(required = true, last = true)]
	pub Command: Vec<String>,
}

use clap::Parser;
use ::BuildVariable::{
	Build::{
		CargoFeaturesEnvironmentVariable::Const as CargoFeaturesEnvironmentVariable,
		CompilerEnvironmentVariable::Const as CompilerEnvironmentVariable,
		DependencyEnvironmentVariable::Const as DependencyEnvironmentVariable,
	},
	Flavour::{
		BrowserEnvironmentVariable::Const as BrowserEnvironmentVariable,
		BundleEnvironmentVariable::Const as BundleEnvironmentVariable,
		CleanEnvironmentVariable::Const as CleanEnvironmentVariable,
		CompileEnvironmentVariable::Const as CompileEnvironmentVariable,
		DebugEnvironmentVariable::Const as DebugEnvironmentVariable,
		ElectronEnvironmentVariable::Const as ElectronEnvironmentVariable,
		MountainEnvironmentVariable::Const as MountainEnvironmentVariable,
	},
	Identity::{
		DirEnvironmentVariable::Const as DirEnvironmentVariable,
		NameEnvironmentVariable::Const as NameEnvironmentVariable,
		PrefixEnvironmentVariable::Const as PrefixEnvironmentVariable,
	},
	Node::{
		NodeEnvironmentVariable::Const as NodeEnvironmentVariable,
		NodeVersionEnvironmentVariable::Const as NodeVersionEnvironmentVariable,
	},
};
use ::BuildEnvironment::Cocoon::Const as CocoonTierDefineEnvironmentVariable;
use ::BuildFallback::{
	Const as DirectoryDefault,
	Name::Const as NameDefault,
	Prefix::Const as PrefixDefault,
};
