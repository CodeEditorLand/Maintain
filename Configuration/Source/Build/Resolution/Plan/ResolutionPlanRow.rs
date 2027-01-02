//! # Build::Resolution::Plan::ResolutionPlanRow: one canonical build plan row
//!
//! ## Contract
//!
//! - `Struct`: the former `ResolutionPlanRow` struct, serde attributes and pub fields verbatim.
//!
//! ## Limits
//!
//! - Row data only.

/// One canonical build plan for a generated route profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Struct {
	/// The plan schema identifier.
	#[serde(rename = "schema")]
	pub Schema: String,

	/// The generated profile name, including the `-reactor` suffix.
	#[serde(rename = "profile")]
	pub Profile: String,

	/// The base route profile name (without `-reactor`).
	#[serde(rename = "base")]
	pub Base: String,

	/// Whether this is the Reactor variation of `Base`.
	#[serde(rename = "reactor")]
	pub Reactor: bool,

	/// The canonical Cargo feature list composed for this profile.
	#[serde(rename = "features")]
	pub Features: Vec<String>,

	/// The Air sidecar's Cargo feature list (`ReactorIndexing` for desktop
	/// Reactor profiles, empty otherwise).
	#[serde(rename = "airFeatures")]
	pub Air_Features: Vec<String>,

	/// The route preset name (`Bundled`, `WorkerBrowser`, `ServerNode`, ...).
	#[serde(rename = "route")]
	pub Route: String,

	/// The Wind route id (`R14`, `R23`, ...).
	#[serde(rename = "landRoute")]
	pub Land_Route: String,

	/// The canonical shell variant (`Bundled/Workbench`, `Mountain`, ...).
	#[serde(rename = "variant")]
	pub Variant: String,

	/// The bundle variant the `LandBundle*` plan row publishes.
	#[serde(rename = "bundleVariant")]
	pub Bundle_Variant: String,

	/// The product flavour table key (`IWTNMMMMMM`, ...).
	#[serde(rename = "flavor")]
	pub Flavor: String,

	/// The resolved icon variant key (`bundled`, `reactor`, ...).
	#[serde(rename = "icon")]
	pub Icon: String,

	/// The compiled artifact output directory relative to the Land root.
	#[serde(rename = "outDir")]
	pub Out_Directory: String,

	/// The package staging path relative to the package root.
	#[serde(rename = "staging")]
	pub Staging: String,

	/// Whether the profile must carry the `DebugREPL` gate for runtime probes.
	#[serde(rename = "requiresDebugRepl")]
	pub Requires_Debug_REPL: bool,

	/// The `LandBundleMode` value (`bundled` or `modules`).
	#[serde(rename = "bundleMode")]
	pub Bundle_Mode: String,

	/// The canonical build command lines for this profile.
	#[serde(rename = "commands")]
	pub Commands: Vec<String>,

	/// The Cargo compiler profile (`dev` or `release`).
	#[serde(rename = "cargoProfile")]
	pub Cargo_Profile: String,

	/// Whether this is a release build.
	#[serde(rename = "release")]
	pub Release: bool,

	/// The route preset's shell dimension (`Tauri`, `Electron`, `Browser`,
	/// `Node`).
	#[serde(rename = "shell")]
	pub Shell: String,

	/// The route preset name (same as `route`; kept for matrix consumers).
	#[serde(rename = "preset")]
	pub Preset: String,

	/// The package path relative to the package root (same as `staging`).
	#[serde(rename = "packagePath")]
	pub Package_Path: String,

	/// The resolved `LandBundleBuildID` for the base route plan row.
	#[serde(rename = "buildId")]
	pub Build_ID: String,

	/// The pinned toolchain requirements for the profile's build tools.
	#[serde(rename = "toolchain")]
	pub Toolchain: Vec<::Dependency::Toolchain::Row>,
}


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde::Serialize;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::{
	Build::{
		Contract::Decision::ContractDecisionRow as Decision_Row,
		Resolution::Route::Table::Route_Row::TableRoute_Row as Route_Row,
	},
	Configuration,
	Configuration::Profile::ConfigurationProfileRow as Profile,
};
