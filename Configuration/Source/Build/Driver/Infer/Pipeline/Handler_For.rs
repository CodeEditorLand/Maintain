//! # Build::Driver::Infer::Pipeline::Handler_For: Resolve one inference hook to its handler, or `None` when the hook is not

/// Resolve one inference hook to its handler, or `None` when the hook is not
/// one of the seven non-retire hooks the runner wires.
pub fn Fn(Hook:&str) -> Option<Handler<Context>> {
	match Hook {
		"scan" => Some(Scan as Handler<Context>),

		"parse" => Some(Parse as Handler<Context>),

		"extract" => Some(Extract as Handler<Context>),

		"lower" => Some(Lower as Handler<Context>),

		"project" => Some(Project as Handler<Context>),

		"verify" => Some(Verify as Handler<Context>),

		"settle" => Some(Settle as Handler<Context>),

		_ => None,
	}
}

use std::path::PathBuf;
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Handler_For;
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
use crate::Build::Driver::Infer::Pipeline::Run::Fn as Run;
use crate::Build::Driver::Infer::Fn as CLI;
