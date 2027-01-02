//! # Build::Driver::Infer::Hook::Project: the `project` hook: run `Rest Model` (re-emit the Element's projections from the store), then digest the pass over the profile

/// The `project` hook: run `Rest Model` (re-emit the Element's projections
/// from the store), then digest the pass over the profile.
pub(crate) fn Fn(Context: &Context) -> Result<Outcome, String> {
	Run_Rest(Context, &[Rest::CLI::Parser::Registry::Model::Const])?;

	let Label = format!("Rest {}", Rest::CLI::Parser::Registry::Model::Const);

	Ok(Outcome {
		Command: Label.clone(),

		Digest: Projective::File::Digest_Of::Fn(&format!(
			"project|{}|{Label}",
			Context.Profile
		)),

		Gate: format!("{Label} exited 0"),

		Receipt: String::new(),
	})
}

use crate::Build::Driver::{
	Infer::{
		Contract::Context::ContractContextRowType as Context,
		Fn as CLI,
		Support::Run_Rest::Fn as Run_Rest,
	},
	Procedure::Outcome::ProcedureOutcomeRow as Outcome,
};
use self::Fn as Project;