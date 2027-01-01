//! # Build::Driver::Substitute::Hook::Verify: The `verify` hook: refresh the derived tables and run the store checks.

/// The `verify` hook: refresh the derived tables and run the store checks.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	crate::Build::Driver::Procedure::Verify::Fn(&Context.Knowledge)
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

use self::Fn as Verify;
