//! # Build::Driver::Substitute::Hook::Settle: The `settle` hook: digest the settle over the service key.

/// The `settle` hook: digest the settle over the service key.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	Ok(crate::Build::Driver::Procedure::Settle_Outcome::Fn(
		"Substitute::Settle",

		&Context.Service,
	))
}

use crate::Build::Driver::{
	Procedure::{
		Outcome::ProcedureOutcomeRow as Outcome,
	},
	Substitute::{
		Contract::{
			Context::ContractContextRowType as Context,
		},
	},
};

use self::Fn as Settle;
