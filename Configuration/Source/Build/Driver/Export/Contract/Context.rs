//! # Build::Driver::Export::Contract::Context: the inputs one export handler reads: profile, plan, knowledge store, rows, root, program, environment, config and arguments

/// The inputs one export handler reads: the profile, the resolved build plan,
/// the knowledge store path, the two pure rows the first two hooks digest, the
/// Land root, the Rest program, the profile environment, the loaded
/// configuration and the build arguments.
#[derive(Clone)]
pub struct ContractContextRowType {
	/// The resolved profile name the plan runs for (the base route profile;
	/// the requested variation is carried by `Plan`).
	pub Profile: String,

	/// The canonical build plan the build CLI resolved for the requested
	/// profile, including any `-reactor` variation and supplied variant
	/// environment; the `package` hook stages exactly this plan. `None` only
	/// in handler fixtures that never package.
	pub Plan: Option<crate::Build::Resolution::Plan::ResolutionPlanRow::Struct>,

	/// The path to the knowledge store.
	pub Knowledge: PathBuf,

	/// The constraint row the `resolve` hook digests.
	pub Constraint: Store::Contract::Constraint::Type,

	/// The selection row the `derive` hook digests.
	pub Selection: Store::Contract::Selection::Type,

	/// The Land repository root.
	pub Root: PathBuf,

	/// The resolved `Rest` binary.
	pub Rest: String,

	/// The resolved profile environment pairs.
	pub Environment: BBTreeMap<String, String>,

	/// The loaded Land configuration.
	pub Config: crate::Configuration::MaintainConfigurationRow,

	/// Arguments passed through to the build command.
	pub BuildArgs: Vec<String>,

	/// The package request carried from the build CLI to the `package` hook.
	pub Package: crate::Build::Package::Stage::Request,
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use crate::Build::Driver::Export::Hook::{
	Build::Fn as Build,
	Package::Fn as Package,
	Stage::Fn as Stage,
};
use self::ContractContextRowType as Context;
