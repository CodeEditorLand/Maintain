//! # Build::Driver::Infer::Hook::Parse: the `parse` hook: run `Rest Fact` (one OXC walk over the pinned source writing the fact tables), then digest the pass over the profile

/// The `parse` hook: run `Rest Fact` (one OXC walk over the pinned source
/// writing the fact tables), then digest the pass over the profile.
pub(crate) fn Fn(Context: &Context) -> Result<Outcome, String> {
	Run_Rest(Context, &[Rest::CLI::Parser::Registry::Fact::Const])?;

	let Label = format!("Rest {}", Rest::CLI::Parser::Registry::Fact::Const);

	Ok(Outcome {
		Command: Label.clone(),

		Digest: Projective::File::Digest_Of::Fn(&format!(
			"parse|{}|{Label}",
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
use self::Fn as Parse;