//! # Build::Driver::Infer::Hook::Project: The `project` hook: run `Rest model` (re-emit the Element's projections

/// The `project` hook: run `Rest model` (re-emit the Element's projections
/// from the store), then digest the pass over the profile.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {
	Run_Rest(Context, &["model"])?;

	Ok(Outcome {
		Command:String::from("Rest model"),

		Digest:Projective::File::Digest_Of::Fn(&format!(
			"project|{}|Rest model",
			Context.Profile
		)),

		Gate:String::from("Rest model exited 0"),

		Receipt:String::new(),
	})
}

use std::path::PathBuf;
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Project;
use crate::Build::Driver::Infer::Contract::Context::Struct as Context;
use crate::Build::Driver::Infer::Hook::Scan::Fn as Scan;
use crate::Build::Driver::Infer::Support::Run_Rest::Fn as Run_Rest;
use crate::Build::Driver::Infer::Hook::Parse::Fn as Parse;
use crate::Build::Driver::Infer::Hook::Extract::Fn as Extract;
use crate::Build::Driver::Infer::Hook::Lower::Fn as Lower;
use crate::Build::Driver::Infer::Support::Upstream_Revision::Fn as Upstream_Revision;
use crate::Build::Driver::Infer::Hook::Verify::Fn as Verify;
use crate::Build::Driver::Infer::Hook::Settle::Fn as Settle;
use crate::Build::Driver::Infer::Pipeline::Handler_For::Fn as Handler_For;
use crate::Build::Driver::Infer::Pipeline::Run::Fn as Run;
use crate::Build::Driver::Infer::Fn as CLI;
