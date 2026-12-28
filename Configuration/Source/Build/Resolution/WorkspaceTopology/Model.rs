//! # WorkspaceTopology::Model: typed workspace topology rows
//!
//! ## Contract
//!
//! - `Package`, `Export_Rule`, `Package_Dependency`, `External_Pin`: the npm
//!   workspace packages, their projected internal export maps, their projected
//!   internal dependency edges and the published internal pins kept verbatim.
//! - `Tsconfig_Path`, `Source_Alias`: the projected `compilerOptions.paths`
//!   entries and source-alias blocks of the TypeScript consumers.
//! - `Crate`, `Workspace_Dependency`, `Crate_Edge`: the discovered Cargo
//!   workspace members, the projected internal `[workspace.dependencies]`
//!   entries and the internal dependency edges declared by member manifests.
//! - `Ownership_Input`: the generated-artifact locations, export subpaths,
//!   alias specifiers and consumer packages handed to the ownership map.
//! - `Finding` and `Map`: the complete derived topology
//!   (`Land.WorkspaceTopology/1`) with drift findings.
//!
//! ## Limits
//!
//! - Plain data only; collection lives in `Collect`, checks in `Check`,
//!   rendering in `Render` and manifest splicing in `Splice`.

/// One npm workspace package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {

	/// Stable topology key (`Root`, `Common`, `Wind`, ...).
	pub Key:String,

	/// npm package name.
	pub Name:String,

	/// Workspace version inherited by internal edges.
	pub Version:String,

	/// Workspace-relative package directory (`.` for the root).
	pub Directory:String,

	/// Workspace-relative `package.json` path.
	pub Manifest:String,

	/// Whether the package is private.
	pub Private:bool,
}

/// One projected `package.json` `exports` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Export_Rule {

	/// Package key that owns the export map.
	pub Package:String,

	/// Export subpath key (`./Generated/*.js`, `./*`, ...).
	pub Subpath:String,

	/// `types` condition target, empty for a plain string target.
	pub Types:String,

	/// `default` condition target or plain string target.
	pub Default:String,
}

/// One projected internal dependency edge of an npm package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package_Dependency {

	/// Package key that declares the edge.
	pub Package:String,

	/// Dependency block (`dependencies`, `devDependencies`).
	pub Group:String,

	/// Target npm package name.
	pub Name:String,

	/// Projected workspace version specifier.
	pub Specifier:String,
}

/// One published internal package pin kept verbatim (never a workspace link).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct External_Pin {

	/// Package key that declares the pin.
	pub Package:String,

	/// Dependency block (`dependencies`, `optionalDependencies`, ...).
	pub Group:String,

	/// npm package name.
	pub Name:String,

	/// Pinned published specifier.
	pub Specifier:String,
}

/// One projected `compilerOptions.paths` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tsconfig_Path {

	/// Workspace-relative `tsconfig*.json` path.
	pub File:String,

	/// Path-mapping key.
	pub Specifier:String,

	/// Path-mapping target (single-element array).
	pub Target:String,
}

/// One projected source-alias entry inside a TypeScript configuration file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source_Alias {

	/// Workspace-relative configuration file path.
	pub File:String,

	/// Workspace-relative directory that contains the configuration file.
	pub Directory:String,

	/// Indentation of the alias entries (tabs).
	pub Indent:String,

	/// Alias specifier prefix.
	pub Specifier:String,

	/// Workspace-relative target directory.
	pub Target:String,

	/// Target directory relative to the configuration file directory.
	pub Relative:String,
}

/// One discovered Cargo workspace member crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crate {

	/// Crate package name.
	pub Name:String,

	/// Workspace-relative crate directory.
	pub Directory:String,

	/// Workspace-relative `Cargo.toml` path.
	pub Manifest:String,

	/// Workspace area (`Substrate` or `Element`).
	pub Group:String,
}

/// One projected internal `[workspace.dependencies]` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace_Dependency {

	/// Dependency key used by member manifests.
	pub Key:String,

	/// Crate package name.
	pub Package:String,

	/// Workspace-relative crate directory.
	pub Path:String,
}

/// One internal dependency edge declared by a member crate.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Crate_Edge {

	/// Workspace-relative directory of the declaring crate.
	pub From:String,

	/// Crate name of the declaring crate.
	pub From_Crate:String,

	/// Workspace-relative directory of the target crate.
	pub To:String,

	/// Crate name of the target crate.
	pub To_Crate:String,

	/// Dependency section (`dependencies`, `build-dependencies`,
	/// `dev-dependencies` or `target.<name>.<section>`).
	pub Section:String,

	/// How the edge is declared (`workspace` or `path`).
	pub Via:String,
}

/// One generated-artifact location, export subpath, alias and consumer set
/// handed to the ownership map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ownership_Input {

	/// Workspace-relative generated or exported location.
	pub Path:String,

	/// Element owner name (`Common`, `Wind`, ...).
	pub Owner:String,

	/// Owning crate name.
	pub Crate:String,

	/// npm package name, empty for a Rust-only location.
	pub Package:String,

	/// Export subpath exposed from the location, empty when none.
	pub Export_Subpath:String,

	/// Source-alias specifier resolving to the location, empty when none.
	pub Alias:String,

	/// Runtime export target, empty when none.
	pub Runtime:String,

	/// Location classification (`GeneratedTypeScript`,
	/// `GeneratedRust`, `GeneratedJavaScript`, `AuthoredTypeScript`, ...).
	pub Kind:String,

	/// Whether the location holds generated artifacts.
	pub Generated:bool,

	/// Packages that export, alias or import the location.
	pub Consumers:Vec<String>,
}

/// One topology drift finding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {

	/// Finding kind from `Contract`.
	pub Kind:String,

	/// Manifest path or projection subject.
	pub Subject:String,

	/// Exact detail with the regeneration command.
	pub Detail:String,
}

/// The complete derived workspace topology (`Land.WorkspaceTopology/1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Map {

	/// Map schema tag.
	pub Schema:String,

	/// Producer that wrote this map.
	pub Generator:String,

	/// npm workspace packages in topology order.
	pub Packages:Vec<Package>,

	/// Projected `exports` rows.
	pub Exports:Vec<Export_Rule>,

	/// Projected internal package dependency rows.
	pub Dependencies:Vec<Package_Dependency>,

	/// Published internal pins kept verbatim.
	pub Pins:Vec<External_Pin>,

	/// Projected `compilerOptions.paths` rows.
	pub Tsconfig_Paths:Vec<Tsconfig_Path>,

	/// Projected source-alias rows.
	pub Source_Aliases:Vec<Source_Alias>,

	/// Discovered Cargo workspace member crates in member order.
	pub Crates:Vec<Crate>,

	/// Projected internal `[workspace.dependencies]` rows.
	pub Workspace_Dependencies:Vec<Workspace_Dependency>,

	/// Internal dependency edges declared by member crates.
	pub Crate_Edges:Vec<Crate_Edge>,

	/// Ownership-map inputs.
	pub Ownership_Inputs:Vec<Ownership_Input>,

	/// Drift findings sorted deterministically.
	pub Findings:Vec<Finding>,
}

impl Map {

	/// The package row with the given topology key.
	pub fn Package(&self, Key:&str) -> Option<&Package> {
		self.Packages.iter().find(|Each| Each.Key == Key)
	}

	/// The export rows of one package key.
	pub fn Exports_Of(&self, Package:&str) -> Vec<&Export_Rule> {
		self.Exports.iter().filter(|Each| Each.Package == Package).collect()
	}

	/// The internal dependency rows of one package key.
	pub fn Dependencies_Of(&self, Package:&str) -> Vec<&Package_Dependency> {
		self.Dependencies
			.iter()
			.filter(|Each| Each.Package == Package)
			.collect()
	}

	/// Number of findings with the given kind.
	pub fn Finding_Count(&self, Kind:&str) -> usize {
		self.Findings.iter().filter(|Each| Each.Kind == Kind).count()
	}
}
