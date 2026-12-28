//! # Build::Driver::Infer::Hook::Parse: The `parse` hook: run `Rest Fact` (one OXC walk over the pinned source

/// The `parse` hook: run `Rest Fact` (one OXC walk over the pinned source
/// writing the fact tables), then digest the pass over the profile.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	Run_Rest(Context, &[Rest::CLI::Parser::Registry::Fact])?;

	Ok(Outcome {
		Command:String::from("Rest Fact"),

		Digest:Projective::File::Digest_Of::Fn(&format!(
			"parse|{}|Rest Fact",

			Context.Profile
		)),

		Gate:String::from("Rest Fact exited 0"),

		Receipt:String::new(),
	})
}

use std::path::PathBuf;

use crate::Build::Driver::{
	Infer::{
		Contract::Context::Struct as Context,
		Fn as CLI,
		Hook::{
			Extract::Fn as Extract,
			Lower::Fn as Lower,
			Project::Fn as Project,
			Scan::Fn as Scan,
			Settle::Fn as Settle,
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

use self::Fn as Parse;
