//! # Build::Driver::Infer::Hook::Verify: The `verify` hook: refresh the derived tables and run the store checks.

/// The `verify` hook: refresh the derived tables and run the store checks.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	crate::Build::Driver::Procedure::Verify::Fn(&Context.Knowledge)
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
			Settle::Fn as Settle,
		},
		Pipeline::{Handler_For::Fn as Handler_For, Run::Fn as Run},
		Support::{
			Run_Rest::Fn as Run_Rest,
			Upstream_Revision::Fn as Upstream_Revision,
		},
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};

use self::Fn as Verify;
