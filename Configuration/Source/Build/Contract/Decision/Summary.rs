//! # Build::Contract::Decision::Summary: One-line plan summary for build output.

use std::collections::{BTreeMap, HashMap};
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Summary;
use crate::Build::Contract::Decision::Struct as Struct;
use crate::Build::Contract::Decision::Resolve::Fn as Resolve;
use crate::Build::Contract::Decision::Env_Pairs::Fn as Env_Pairs;
use crate::Build::Contract::Decision::Normalize_Mode::Fn as Normalize_Mode;
use crate::Build::Contract::Decision::Normalize_Variant::Fn as Normalize_Variant;
use crate::Build::Contract::Decision::Variant_Plan::Fn as Variant_Plan;

/// One-line plan summary for build output.
pub fn Fn(Plan:&Struct) -> String {
	format!(
		"profile={} route={} mode={} variant={} entry={} base={} buildId={} release={}",
		Plan.Profile,
		Plan.Route,
		Plan.Mode,
		Plan.Variant,
		Plan.Entry,
		Plan.Base,
		Plan.BuildId,
		Plan.Release
	)
}
