
//! # Build::Argument: the environment-driven argument set
//!
//! ## What this is
//!
//! Every switch the environment-driven build accepts: the project directory,
//! the base name and bundle prefix, the workbench and compiler flavours, the
//! tier fan-out the script pass produced, the Node.js environment and
//! sidecar version, and the build command itself.
//!
//! ## Why it exists
//!
//! The wrapper scripts describe a build entirely through variables, so each
//! switch is both a flag and a variable. One struct means the flag and the
//! variable cannot disagree about a name, and `Argument::Struct::parse()` is
//! the only reader of either.
//!
//! ## What it refuses
//!
//! - A renamed variable: every `env` name is the shipped literal.
//! - A derived flag name: each long name is written out in PascalCase.
//! - A default outside `Fallback`: the three defaults live in one place.
//!
//! Implementation detail: `DirEnv`, `NameEnv`, `PrefixEnv`, `BrowserEnv`,
//! `BundleEnv`, `CompileEnv`, `CleanEnv`, `DebugEnv`, `MountainEnv`,
//! `ElectronEnv`, `CompilerEnv`, `CargoFeaturesEnv`, `DependencyEnv`,
//! `NodeEnv` and `NodeVersionEnv` are the variable names this struct's own
//! attributes read, and no other definition reads them.

use clap::Parser;

use crate::Build::Environment::Cocoon::Const as CocoonEsbuildDefineEnv;
use crate::Build::Fallback::Const as DirectoryDefault;
use crate::Build::Fallback::Name::Const as NameDefault;
use crate::Build::Fallback::Prefix::Const as PrefixDefault;

/// The variable naming the project directory.
const DirEnv:&str = "MOUNTAIN_DIR";

/// The variable naming the base product name.
const NameEnv:&str = "MOUNTAIN_ORIGINAL_BASE_NAME";

/// The variable naming the bundle identifier prefix.
const PrefixEnv:&str = "MOUNTAIN_BUNDLE_ID_PREFIX";

/// The variable enabling the browser flavour.
const BrowserEnv:&str = "Browser";

/// The variable enabling the bundle flavour.
const BundleEnv:&str = "Bundle";

/// The variable enabling the compile flavour.
const CompileEnv:&str = "Compile";

/// The variable enabling the clean flavour.
const CleanEnv:&str = "Clean";

/// The variable enabling the debug flavour.
const DebugEnv:&str = "Debug";

/// The variable selecting the Mountain workbench.
const MountainEnv:&str = "Mountain";

/// The variable selecting the Electron workbench.
const ElectronEnv:&str = "Electron";

/// The variable naming the compiler variant.
const CompilerEnv:&str = "Compiler";

/// The variable carrying the Cargo feature list.
const CargoFeaturesEnv:&str = "CargoFeatures";

/// The variable carrying the dependency source.
const DependencyEnv:&str = "Dependency";

/// The variable naming the Node.js environment.
const NodeEnv:&str = "NODE_ENV";

/// The variable naming the Node.js sidecar version.
const NodeVersionEnv:&str = "NODE_VERSION";

/// The environment-driven argument set of one build.
#[derive(Parser, Debug, Clone)]
#[command(
	author,
	version,
	about = "Prepares, builds, and restores project configurations."
)]
pub struct Struct {
	/// The project directory that holds the manifests.
	#[arg(long = "Directory", env = DirEnv, default_value = DirectoryDefault)]
	pub Directory:String,

	/// The original base name of the project.
	#[arg(long = "Name", env = NameEnv, default_value = NameDefault)]
	pub Name:String,

	/// The reverse-domain prefix of the bundle identifier.
	#[arg(long = "Prefix", env = PrefixEnv, default_value = PrefixDefault)]
	pub Prefix:String,

	/// A browser-specific build flavour.
	#[arg(long = "Browser", env = BrowserEnv)]
	pub Browser:Option<String>,

	/// A bundling-specific build flavour.
	#[arg(long = "Bundle", env = BundleEnv)]
	pub Bundle:Option<String>,

	/// A compile-specific build flavour.
	#[arg(long = "Compile", env = CompileEnv)]
	pub Compile:Option<String>,

	/// A clean-specific build flavour.
	#[arg(long = "Clean", env = CleanEnv)]
	pub Clean:Option<String>,

	/// A debug-specific build flavour.
	#[arg(long = "Debug", env = DebugEnv)]
	pub Debug:Option<String>,

	/// The Mountain workbench profile.
	#[arg(long = "Mountain", env = MountainEnv)]
	pub Mountain:Option<String>,

	/// The Electron workbench profile.
	#[arg(long = "Electron", env = ElectronEnv)]
	pub Electron:Option<String>,

	/// The compiler variant, when one is selected.
	#[arg(long = "Compiler", env = CompilerEnv)]
	pub Compiler:Option<String>,

	/// The Cargo features the tier selection produced.
	#[arg(long = "CargoFeatures", env = CargoFeaturesEnv)]
	pub CargoFeatures:Option<String>,

	/// The Cocoon esbuild defines the tier selection produced.
	#[arg(long = "CocoonEsbuildDefine", env = CocoonEsbuildDefineEnv)]
	pub CocoonEsbuildDefine:Option<String>,

	/// The dependency source, as `org/repo`, `true`, or free text.
	#[arg(long = "Dependency", env = DependencyEnv)]
	pub Dependency:Option<String>,

	/// The Node.js environment.
	#[arg(long = "Environment", env = NodeEnv)]
	pub Environment:Option<String>,

	/// The Node.js sidecar version to bundle.
	#[arg(long = "NodeVersion", env = NodeVersionEnv)]
	pub NodeVersion:Option<String>,

	/// The build command and its arguments.
	#[arg(required = true, last = true)]
	pub Command:Vec<String>,
}
