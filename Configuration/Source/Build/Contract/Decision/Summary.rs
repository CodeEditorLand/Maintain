//! # Build::Contract::Decision::Summary: One-line plan summary for build output.

/// One-line plan summary for build output.
pub fn Fn(Plan:&ContractDecisionRow) -> String {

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

use crate::Build::Contract::Decision::{
	ContractDecisionRow,
};

use self::Fn as Summary;
