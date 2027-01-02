//! # Build::Resolution::Plan::Context: the resolved build context (struct + Publish)
//!
//! ## Contract
//!
//! - `Struct`: the former `Context` struct and `impl Context` Publish method verbatim.
//!
//! ## Limits
//!
//! - Data/method leaf only.

/// The resolved build context: the canonical plan plus the pieces the build
/// driver and CLI presenters consume without resolving anything again.
pub struct Struct {
	/// The canonical build plan for the requested profile.
	pub Plan: ResolutionPlanRow,

	/// The configured profile entry, or the Route-record entry synthesized for
	/// a generated route profile.
	pub Entry: Profile,

	/// The resolved Route/Variant row, when the profile maps onto the Route
	/// record.
	pub Route: Option<Route_Row>,

	/// The resolved `LandBundle*` Decision row for the base profile.
	pub Decision: Decision_Row,

	/// The canonical resolved environment before shell merging, Node runtime
	/// selection, upstream-test flags and environment-derived tier features.
	pub Environment: BBTreeMap<String, String>,

	/// Whether the profile builds the Rest server tree (`Browser`/`Node`
	/// shells, or a configured web-shaped profile).
	pub Server_Shell: bool,
}

impl Struct {
	/// Publish the resolved Route row, Decision row, Cargo features, icon key
	/// and Air features into one build environment. Caller-owned layers (the
	/// shell environment, `--Env`, Node runtime selection, test flags and
	/// environment-derived tier features) stay outside this canonical set.
	pub fn Publish(&self, Environment: &mut BBTreeMap<String, String>) {
		Publish_Resolved(
			&self.Route,
			&self.Decision,
			&self.Plan.Features,
			&self.Plan.Icon,
			&self.Plan.Air_Features,
			Environment,
		);
	}
}


use super::Publish_Resolved::Fn as Publish_Resolved;
use super::ResolutionPlanRow::Struct as ResolutionPlanRow;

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
