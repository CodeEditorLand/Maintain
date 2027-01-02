//! # Build::Resolution::Plan::Critical_Keys: one authored build-plan constant
//!
//! ## Contract
//!
//! - `Const`: the former `Plan::Critical_Keys` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// The plan-critical environment keys a manual override may not contradict.
pub(super) const Const: &[&str] = &[
	"CargoFeatures",
	"AirFeatures",
	"IconVariant",
	"LAND_REACTOR_INDEXING",
	Common::Domain::Route::Environment::Profile,
	"LandBundleProfile",
	"LandBundleMode",
	"LandBundleVariant",
	"LandBundleRoute",
	"LandBundleBase",
	"LandBundleBuildID",
	"LandBundleRelease",
	"LandBundleEntry",
	"LandBundleShims",
	"LandBundleOverlays",
	"LandPreset",
	Common::Domain::Route::Environment::Route,
	"Variant",
	"Product",
	"Pack",
	"Boot",
	Common::Domain::Route::Environment::Shell,
	Common::Domain::Route::Environment::Workbench,
	Common::Domain::Route::Environment::Compile,
	Common::Domain::Route::Environment::Transport,
	Common::Domain::Route::Environment::ExtensionHost,
];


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
