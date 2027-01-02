//! # Build::Resolution::Plan::Schema_ID: one authored build-plan constant
//!
//! ## Contract
//!
//! - `Const`: the former `Plan::Schema_ID` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// The plan document schema identifier.
pub const Const: &str = "land.build-plan/1";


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
