//! # Build::Driver::Infer::Hook::Settle: The `settle` hook: digest the settle over the profile and name its gate.

/// The `settle` hook: digest the settle over the profile and name its gate.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	Ok(crate::Build::Driver::Procedure::Settle_Outcome::Fn(
		"Infer::Settle",

		&Context.Profile,
	))
}

use std::path::PathBuf;

use crate::Build::Driver::{
	Infer::{
		Contract::Context::Struct as Context,
		Fn as CLI,
		Hook::{
			Extract::Fn as Extract,
			Lower::Fn as Lower,
			Parse::Fn as Parse,
			Project::Fn as Project,
			Scan::Fn as Scan,
			Verify::Fn as Verify,
		},
		Pipeline::{Handler_For::Fn as Handler_For, Run::Fn as Run},
		Support::{
			Run_Rest::Fn as Run_Rest,
			Upstream_Revision::Fn as Upstream_Revision,
		},
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};

use self::Fn as Settle;
