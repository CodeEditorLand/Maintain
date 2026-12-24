//! # Build::Driver::Infer::Contract::Context: What one inference hook is handed.

use std::path::PathBuf;
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Struct as Context;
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
use crate::Build::Driver::Infer::Pipeline::Run::Fn as Run;
use crate::Build::Driver::Infer::Fn as CLI;

/// What one inference hook is handed.
pub struct Struct {
	/// The profile name the plan was derived for.
	pub Profile:String,

	/// The knowledge store path.
	pub Knowledge:PathBuf,

	/// The Land root.
	pub Root:PathBuf,

	/// The resolved `Rest` binary, absolute and profile-ordered.
	pub Rest:String,

	/// The profile environment pairs passed to child processes.
	pub Environment:Vec<(String, String)>,
}
