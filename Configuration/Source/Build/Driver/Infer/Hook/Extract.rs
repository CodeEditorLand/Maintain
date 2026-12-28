//! # Build::Driver::Infer::Hook::Extract: The `extract` hook: digest the refreshed key space of the fact tables.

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

use std::path::PathBuf;

use crate::Build::Driver::{
	Infer::{
		Contract::Context::Struct as Context,
		Fn as CLI,
		Hook::{
			Lower::Fn as Lower,
			Parse::Fn as Parse,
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

use self::Fn as Extract;
