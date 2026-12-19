//! # Build::Argument: the environment-driven argument set
//!
//! ## Contract
//!
//! - `Struct`: clap `Parser` for every environment-driven build switch; each
//!   switch field has a PascalCase long flag and an environment variable name,
//!   the directory, name and prefix fields have a `Fallback` default, and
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

use clap::Parser;

use crate::Build::{
	Environment::Cocoon::Const as CocoonEsbuildDefineEnvironmentVariable,
	Fallback::{
		Const as DirectoryDefault,
		Name::Const as NameDefault,
		Prefix::Const as PrefixDefault,
	},
};

/// The variable naming the project directory.
const DirEnvironmentVariable:&str = "MOUNTAIN_DIR";

/// The variable naming the base product name.
const NameEnvironmentVariable:&str = "MOUNTAIN_ORIGINAL_BASE_NAME";

/// The variable naming the bundle identifier prefix.
const PrefixEnvironmentVariable:&str = "MOUNTAIN_BUNDLE_ID_PREFIX";

/// The variable enabling the browser flavour.
const BrowserEnvironmentVariable:&str = "Browser";

/// The variable enabling the bundle flavour.
const BundleEnvironmentVariable:&str = "Bundle";

/// The variable enabling the compile flavour.
const CompileEnvironmentVariable:&str = "Compile";

/// The variable enabling the clean flavour.
const CleanEnvironmentVariable:&str = "Clean";

/// The variable enabling the debug flavour.
const DebugEnvironmentVariable:&str = "Debug";

/// The variable selecting the Mountain workbench.
const MountainEnvironmentVariable:&str = "Mountain";

/// The variable selecting the Electron workbench.
const ElectronEnvironmentVariable:&str = "Electron";

/// The variable naming the compiler variant.
const CompilerEnvironmentVariable:&str = "Compiler";

/// The variable carrying the Cargo feature list.
const CargoFeaturesEnvironmentVariable:&str = "CargoFeatures";

/// The variable carrying the dependency source.
const DependencyEnvironmentVariable:&str = "Dependency";

/// The variable naming the Node.js environment.
const NodeEnvironmentVariable:&str = "NODE_ENV";

/// The variable naming the Node.js sidecar version.
const NodeVersionEnvironmentVariable:&str = "NODE_VERSION";

/// The environment-driven argument set of one build.
#[derive(Parser, Debug, Clone)]
#[command(
	author,
	version,
	about = "Prepares, builds, and restores project configurations."
)]
pub struct Struct {
	/// The project directory that holds the manifests.
	#[arg(long = "Directory", env = DirEnvironmentVariable, default_value = DirectoryDefault)]
	pub Directory:String,

	/// The original base name of the project.
	#[arg(long = "Name", env = NameEnvironmentVariable, default_value = NameDefault)]
	pub Name:String,

	/// The reverse-domain prefix of the bundle identifier.
	#[arg(long = "Prefix", env = PrefixEnvironmentVariable, default_value = PrefixDefault)]
	pub Prefix:String,

	/// A browser-specific build flavour.
	#[arg(long = "Browser", env = BrowserEnvironmentVariable)]
	pub Browser:Option<String>,

	/// A bundling-specific build flavour.
	#[arg(long = "Bundle", env = BundleEnvironmentVariable)]
	pub Bundle:Option<String>,

	/// A compile-specific build flavour.
	#[arg(long = "Compile", env = CompileEnvironmentVariable)]
	pub Compile:Option<String>,

	/// A clean-specific build flavour.
	#[arg(long = "Clean", env = CleanEnvironmentVariable)]
	pub Clean:Option<String>,

	/// A debug-specific build flavour.
	#[arg(long = "Debug", env = DebugEnvironmentVariable)]
	pub Debug:Option<String>,

	/// The Mountain workbench profile.
	#[arg(long = "Mountain", env = MountainEnvironmentVariable)]
	pub Mountain:Option<String>,

	/// The Electron workbench profile.
	#[arg(long = "Electron", env = ElectronEnvironmentVariable)]
	pub Electron:Option<String>,

	/// The compiler variant. Rest is the default: it compiles a project once
	/// per root in ~6 s, where esbuild's loader is the slower path for the
	/// whole editor tree.
	#[arg(
		long = "Compiler",
		env = CompilerEnvironmentVariable,
		default_value = "Rest"
	)]
	pub Compiler:Option<String>,

	/// The Cargo features the tier selection produced.
	#[arg(long = "CargoFeatures", env = CargoFeaturesEnvironmentVariable)]
	pub CargoFeatures:Option<String>,

	/// The Cocoon esbuild defines the tier selection produced.
	#[arg(long = "CocoonEsbuildDefine", env = CocoonEsbuildDefineEnvironmentVariable)]
	pub CocoonEsbuildDefine:Option<String>,

	/// The dependency source, as `org/repo`, `true`, or free text.
	#[arg(long = "Dependency", env = DependencyEnvironmentVariable)]
	pub Dependency:Option<String>,

	/// The Node.js environment.
	#[arg(long = "Environment", env = NodeEnvironmentVariable)]
	pub Environment:Option<String>,

	/// The Node.js sidecar version to bundle.
	#[arg(long = "NodeVersion", env = NodeVersionEnvironmentVariable)]
	pub NodeVersion:Option<String>,

	/// The build command and its arguments.
	#[arg(required = true, last = true)]
	pub Command:Vec<String>,
}
