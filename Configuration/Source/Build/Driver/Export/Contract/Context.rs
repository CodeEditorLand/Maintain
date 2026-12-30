//! # Build::Driver::Export::Contract::Context: The inputs one export handler reads: the profile, the knowledge store path,

/// The inputs one export handler reads: the profile, the resolved build plan,
/// the knowledge store path, the two pure rows the first two hooks digest, the
/// Land root, the Rest program, the profile environment, the loaded
/// configuration and the build arguments.
#[derive(Clone)]
pub struct Struct {
	/// The resolved profile name the plan runs for (the base route profile;
	/// the requested variation is carried by `Plan`).
	pub Profile:String,

	/// The canonical build plan the build CLI resolved for the requested
	/// profile, including any `-reactor` variation and supplied variant
	/// environment; the `package` hook stages exactly this plan. `None` only
	/// in handler fixtures that never package.
	pub Plan:Option<crate::Build::Resolution::Plan::Struct>,

	/// The path to the knowledge store.
	pub Knowledge:PathBuf,

	/// The constraint row the `resolve` hook digests.
	pub Constraint:Store::Contract::Constraint::Type,

	/// The selection row the `derive` hook digests.
	pub Selection:Store::Contract::Selection::Type,

	/// The Land repository root.
	pub Root:PathBuf,

	/// The resolved `Rest` binary.
	pub Rest:String,

	/// The resolved profile environment pairs.
	pub Environment:BBTreeMap<String, String>,

	/// The loaded Land configuration.
	pub Config:crate::Configuration::Struct,

	/// Arguments passed through to the build command.
	pub BuildArgs:Vec<String>,

	/// The package request carried from the build CLI to the `package` hook.
	pub Package:crate::Build::Package::Stage::Request,
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use crate::Build::Driver::{
	Export::{
		Bundle::{
			Bundle_Path::Fn as Bundle_Path,
			Distribution_Configured::Fn as Distribution_Configured,
			Find_App::Fn as Find_App,
			Find_Files::Fn as Find_Files,
			NonEmpty::Fn as NonEmpty,
			Tier::Fn as Tier,
		},
		Distribution::{
			Updater_Manifest::Fn as Updater_Manifest,
			Verify_Command::Fn as Verify_Command,
			Verify_Distribution::Fn as Verify_Distribution,
		},
		Hook::{
			Build::Fn as Build,
			Compile::Fn as Compile,
			Derive::Fn as Derive,
			Package::Fn as Package,
			Resolve::Fn as Resolve,
			Settle::Fn as Settle,
			Stage::Fn as Stage,
			Verify::Fn as Verify,
		},
		Pipeline::{Handler_For::Fn as Handler_For, Run::Fn as Run},
		Store::{
			Absent::Fn as Absent,
			Locked::Fn as Locked,
			Refresh_Derived::Fn as Refresh_Derived,
			Refresh_Store::Fn as Refresh_Store,
			Retry::Fn as Retry,
		},
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};
use self::Struct as Context;
