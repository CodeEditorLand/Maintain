//! # Build::Driver::Infer::Hook::Verify: The `verify` hook: refresh the derived tables and run the store checks.

/// The `verify` hook: refresh the derived tables and run the store checks.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	crate::Build::Driver::Procedure::Verify::Fn(&Context.Knowledge)
}

use crate::Build::Driver::{
	Infer::{
		Contract::Context::ContractContextRowType as Context,
	},
	Procedure::{
		Outcome::ProcedureOutcomeRow as Outcome,
	},
};

use self::Fn as Verify;
