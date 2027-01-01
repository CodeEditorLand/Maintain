//! # Build::Driver::Export::Hook::Settle: The `settle` hook: digest the settle over the profile and name its command

/// The `settle` hook: digest the settle over the profile and name its command
/// and gate.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	Ok(crate::Build::Driver::Procedure::Settle_Outcome::Fn(
		"Export::Settle",

		&Context.Profile,
	))
}

use crate::Build::Driver::{
	Export::{
		Contract::Context::ContractContextRowType as Context,
		Hook::{
			Build::Fn as Build,
		},
	},
	Procedure::{
		Outcome::ProcedureOutcomeRow as Outcome,
	},
};

use self::Fn as Settle;
