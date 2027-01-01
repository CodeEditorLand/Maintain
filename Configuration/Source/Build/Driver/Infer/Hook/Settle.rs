//! # Build::Driver::Infer::Hook::Settle: The `settle` hook: digest the settle over the profile and name its gate.

/// The `settle` hook: digest the settle over the profile and name its gate.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	Ok(crate::Build::Driver::Procedure::Settle_Outcome::Fn(
		"Infer::Settle",

		&Context.Profile,
	))
}

use crate::Build::Driver::{
	Infer::{
		Contract::Context::ContractContextRowType as Context,
	},
	Procedure::{
		Outcome::ProcedureOutcomeRow as Outcome,
	},
};

use self::Fn as Settle;
