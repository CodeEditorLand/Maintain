//! # Build::Driver::Infer::Hook::Extract: The `extract` hook: digest the refreshed key space of the fact tables.

use std::path::PathBuf;
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Extract;
use crate::Build::Driver::Infer::Contract::Context::Struct as Context;
use crate::Build::Driver::Infer::Hook::Scan::Fn as Scan;
use crate::Build::Driver::Infer::Support::Run_Rest::Fn as Run_Rest;
use crate::Build::Driver::Infer::Hook::Parse::Fn as Parse;
use crate::Build::Driver::Infer::Hook::Lower::Fn as Lower;
use crate::Build::Driver::Infer::Support::Upstream_Revision::Fn as Upstream_Revision;
use crate::Build::Driver::Infer::Hook::Project::Fn as Project;
use crate::Build::Driver::Infer::Hook::Verify::Fn as Verify;
use crate::Build::Driver::Infer::Hook::Settle::Fn as Settle;
use crate::Build::Driver::Infer::Pipeline::Handler_For::Fn as Handler_For;
use crate::Build::Driver::Infer::Pipeline::Run::Fn as Run;
use crate::Build::Driver::Infer::Fn as CLI;

/// The `extract` hook: digest the refreshed key space of the fact tables.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {
	M!(Guard(
		Context.Knowledge.is_file(),
		format!("store absent: {}", Context.Knowledge.display())
	));

	let Keys = Store::Inventory::Key::Collect(&Context.Knowledge)?;

	Ok(Outcome {
		Command:String::from("Store::Inventory::Key::Collect"),

		Digest:Projective::File::Digest_Of::Fn(&format!(
			"extract|{}|{}",
			Context.Profile,
			Keys.len()
		)),

		Gate:String::from("fact tables readable"),

		Receipt:String::new(),
	})
}
