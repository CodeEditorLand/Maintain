//! # Build::Driver::Substitute::Pipeline::Run: Fold the substitution plan through `Store::Workflow::Procedure::Advance::Fn`: one

/// Fold the substitution plan through
/// `Store::Workflow::Procedure::Advance::Fn`: one handler call per step in
/// order, `Ran` on `Ok`, `Refused` plus a stop on `Err`. Returns the steps
/// folded so far and the first refusal, or `Ok(())` when every step ran.
pub fn Fn(
	Plan:&[Store::Workflow::Step::Type],

	Context:&Context,
) -> (Vec<Store::Workflow::Step::Type>, Result<(), String>) {

	crate::Build::Driver::Procedure::Run::Fn(
		Plan,

		Context,

		Handler_For,

		"substitute",
	)
}

use crate::Build::Driver::{
	Substitute::{
		Contract::{
			Context::ContractContextRowType as Context,
		},
		Pipeline::{
			Handler_For::Fn as Handler_For,
		},
	},
};

use self::Fn as Run;
