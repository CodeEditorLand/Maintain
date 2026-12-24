//! # Build::Driver::Infer::Hook::Scan: The `scan` hook: the pinned upstream root must exist; digest the scan

use std::path::PathBuf;
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Scan;
use crate::Build::Driver::Infer::Contract::Context::Struct as Context;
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

/// The `scan` hook: the pinned upstream root must exist; digest the scan
/// input over the profile and the upstream address.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {
	let Upstream = Context.Root.join("Dependency/Microsoft/Dependency/Editor");

	M!(Guard(
		Upstream.is_dir(),
		format!("upstream absent: {}", Upstream.display())
	));

	Ok(Outcome {
		Command:String::from("Rest facts scan"),

		Digest:Projective::File::Digest_Of::Fn(&format!(
			"scan|{}|Dependency/Microsoft/Dependency/Editor",
			Context.Profile
		)),

		Gate:String::from("upstream present"),

		Receipt:String::new(),
	})
}
