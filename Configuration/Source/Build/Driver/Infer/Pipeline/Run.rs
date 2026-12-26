//! # Build::Driver::Infer::Pipeline::Run: Fold the inference plan through `Store::Workflow::Procedure::Advance::Fn`: one handler

/// Fold the inference plan through `Store::Workflow::Procedure::Advance::Fn`:
/// one handler call per step in order, `Ran` on `Ok`, `Refused` plus a stop on
/// `Err`. Returns the steps folded so far and the first refusal, or `Ok(())`
/// when every step ran.
pub fn Fn(
	Plan:&[Store::Workflow::Step::Type],

	Context:&Context,
) -> (Vec<Store::Workflow::Step::Type>, Result<(), String>) {

	crate::Build::Driver::Procedure::Run::Fn(
		Plan,

		Context,

		Handler_For,

		"infer",
	)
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
			Verify::Fn as Verify,
		},
		Pipeline::Handler_For::Fn as Handler_For,
		Support::{
			Run_Rest::Fn as Run_Rest,
			Upstream_Revision::Fn as Upstream_Revision,
		},
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};

use self::Fn as Run;
