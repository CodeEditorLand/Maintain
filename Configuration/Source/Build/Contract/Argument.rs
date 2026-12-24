//! # Build::Contract::Argument: the environment-driven argument set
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
	Contract::{
		Environment::Cocoon::Const as CocoonTierDefineEnvironmentVariable,
		Fallback::{
			Const as DirectoryDefault,
			Name::Const as NameDefault,
			Prefix::Const as PrefixDefault,
		},
	},
};

use crate::Build::Contract::Argument::Variable::Identity::DirEnvironmentVariable::Const as DirEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Identity::NameEnvironmentVariable::Const as NameEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Identity::PrefixEnvironmentVariable::Const as PrefixEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Flavour::BrowserEnvironmentVariable::Const as BrowserEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Flavour::BundleEnvironmentVariable::Const as BundleEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Flavour::CompileEnvironmentVariable::Const as CompileEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Flavour::CleanEnvironmentVariable::Const as CleanEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Flavour::DebugEnvironmentVariable::Const as DebugEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Flavour::MountainEnvironmentVariable::Const as MountainEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Flavour::ElectronEnvironmentVariable::Const as ElectronEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Build::CompilerEnvironmentVariable::Const as CompilerEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Build::CargoFeaturesEnvironmentVariable::Const as CargoFeaturesEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Build::DependencyEnvironmentVariable::Const as DependencyEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Node::NodeEnvironmentVariable::Const as NodeEnvironmentVariable;
use crate::Build::Contract::Argument::Variable::Node::NodeVersionEnvironmentVariable::Const as NodeVersionEnvironmentVariable;

/// The environment-driven argument set of one build.
#[derive(Parser, Debug, Clone)]
#[command(
	author,
	version,
	about = "Prepares, builds, and restores project configurations."
)]
pub struct Struct {
	/// The project directory that holds the manifests.
	#[arg(long = "Directory", env = DirEnvironmentVariable, default_value = DirectoryDefault, alias = "directory")]
	pub Directory:String,

	/// The original base name of the project.
	#[arg(long = "Name", env = NameEnvironmentVariable, default_value = NameDefault, alias = "name")]
	pub Name:String,

	/// The reverse-domain prefix of the bundle identifier.
	#[arg(long = "Prefix", env = PrefixEnvironmentVariable, default_value = PrefixDefault, alias = "prefix")]
	pub Prefix:String,

	/// A browser-specific build flavour.
	#[arg(long = "Browser", env = BrowserEnvironmentVariable, alias = "browser")]
	pub Browser:Option<String>,

	/// A bundling-specific build flavour.
	#[arg(long = "Bundle", env = BundleEnvironmentVariable, alias = "bundle")]
	pub Bundle:Option<String>,

	/// A compile-specific build flavour.
	#[arg(long = "Compile", env = CompileEnvironmentVariable, alias = "compile")]
	pub Compile:Option<String>,

	/// A clean-specific build flavour.
	#[arg(long = "Clean", env = CleanEnvironmentVariable, alias = "clean")]
	pub Clean:Option<String>,

	/// A debug-specific build flavour.
	#[arg(long = "Debug", env = DebugEnvironmentVariable, alias = "debug")]
	pub Debug:Option<String>,

	/// The Mountain workbench profile.
	#[arg(long = "Mountain", env = MountainEnvironmentVariable, alias = "mountain")]
	pub Mountain:Option<String>,

	/// The Electron workbench profile.
	#[arg(long = "Electron", env = ElectronEnvironmentVariable, alias = "electron")]
	pub Electron:Option<String>,

	/// The compiler variant. Rest is the default: it compiles a project once
	/// per root in ~6 s for the whole editor tree.
	#[arg(
		long = "Compiler",
		env = CompilerEnvironmentVariable,
		default_value = "Rest",
		alias = "compiler"
	)]
	pub Compiler:Option<String>,

	/// The Cargo features the tier selection produced.
	#[arg(long = "CargoFeatures", env = CargoFeaturesEnvironmentVariable, aliases = ["cargofeatures", "cargo-features"])]
	pub CargoFeatures:Option<String>,

	/// The Cocoon tier defines the tier selection produced.
	#[arg(long = "CocoonTierDefine", env = CocoonTierDefineEnvironmentVariable, aliases = ["cocoontierdefine", "cocoon-tier-define"])]
	pub CocoonTierDefine:Option<String>,

	/// The dependency source, as `org/repo`, `true`, or free text.
	#[arg(long = "Dependency", env = DependencyEnvironmentVariable, alias = "dependency")]
	pub Dependency:Option<String>,

	/// The Node.js environment.
	#[arg(long = "Environment", env = NodeEnvironmentVariable, alias = "environment")]
	pub Environment:Option<String>,

	/// The Node.js sidecar version to bundle.
	#[arg(long = "NodeVersion", env = NodeVersionEnvironmentVariable, aliases = ["nodeversion", "node-version"])]
	pub NodeVersion:Option<String>,

	/// The build command and its arguments.
	#[arg(required = true, last = true)]
	pub Command:Vec<String>,
}

pub mod Variable;
