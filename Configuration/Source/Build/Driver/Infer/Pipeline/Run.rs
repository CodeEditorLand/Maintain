//! # Build::Driver::Infer::Pipeline::Run: Fold the inference plan through `Store::Workflow::Procedure::Advance::Fn`: one handler

use std::path::PathBuf;
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Run;
use crate::Build::Driver::Infer::Contract::Context::Struct as Context;
use crate::Build::Driver::Infer::Hook::Scan::Fn as Scan;
use crate::Build::Driver::Infer::Support::Run_Rest::Fn as Run_Rest;
use crate::Build::Driver::Infer::Hook::Parse::Fn as Parse;
use crate::Build::Driver::Infer::Hook::Extract::Fn as Extract;
use crate::Build::Driver::Infer::Hook::Lower::Fn as Lower;
use crate::Build::Driver::Infer::Support::Upstream_Revision::Fn as Upstream_Revision;
use crate::Build::Driver::Infer::Hook::Project::Fn as Project;
use crate::Build::Driver::Infer::Hook::Verify::Fn as Verify;
use crate::Build::Driver::Infer::Hook::Settle::Fn as Settle;
use crate::Build::Driver::Infer::Pipeline::Handler_For::Fn as Handler_For;
use crate::Build::Driver::Infer::Fn as CLI;

/// Fold the inference plan through `Store::Workflow::Procedure::Advance::Fn`: one handler
/// call per step in order, `Ran` on `Ok`, `Refused` plus a stop on `Err`.
/// Returns the steps folded so far and the first refusal, or `Ok(())` when
/// every step ran.
pub fn Fn(
	Plan:&[Store::Workflow::Step::Type],

	Context:&Context,
) -> (Vec<Store::Workflow::Step::Type>, Result<(), String>) {
	crate::Build::Driver::Procedure::Run::Fn(Plan, Context, Handler_For, "infer")
}
