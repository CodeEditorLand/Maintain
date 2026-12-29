//! # Build::Contract::Decision::Summary: One-line plan summary for build output.

/// One-line plan summary for build output.
pub fn Fn(Plan:&Struct) -> String {
	format!(
		"profile={} route={} mode={} variant={} entry={} base={} buildID={} release={}",
		Plan.Profile,
		Plan.Route,
		Plan.Mode,
		Plan.Variant,
		Plan.Entry,
		Plan.Base,
		Plan.BuildID,
		Plan.Release
	)
}

use std::collections::{BTreeMap, HashMap};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Contract::Decision::{
		Environment_Pairs::Fn as Environment_Pairs,
		Normalize_Mode::Fn as Normalize_Mode,
		Normalize_Variant::Fn as Normalize_Variant,
		Resolve::Fn as Resolve,
		Struct,
		Variant_Plan::Fn as Variant_Plan,
	},
};
use self::Fn as Summary;
