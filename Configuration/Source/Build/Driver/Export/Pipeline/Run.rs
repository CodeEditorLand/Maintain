//! # Build::Driver::Export::Pipeline::Run: Fold the export plan through `Store::Workflow::Procedure::Advance::Fn`: one handler call
//!
//! ## Contract
//!
//! - `Fn(Plan, Context)`: folds the export plan in order, marking `Ran` on a
//!   hook's `Ok`, `Refused` plus a stop on its `Err`, and refusing an unknown
//!   hook as `unknown export hook: <hook>`.
//! - With the opt-in `Reactor` Cargo feature and `LAND_REACTOR_BUILD_STAGES`
//!   truthy, the fold runs through one `Build::Coordinator` session
//!   (`Coordinator::Wiring::Run_Export::Fn`): one ordered stage per plan step, each hook
//!   body on a blocking worker thread, `Advance` applied per settlement. The
//!   returned `(Steps, Result)` and error text are identical to the synchronous
//!   fold. Inside a Tokio runtime or when the current-thread runtime cannot be
//!   built, the synchronous fold below is the fallback.

/// Fold the export plan through `Store::Workflow::Procedure::Advance::Fn`: one
/// handler call per step in order, `Ran` on `Ok`, `Refused` plus a stop on
/// `Err`. Returns the steps folded so far and the first refusal, or `Ok(())`
/// when every step ran.
pub fn Fn(
	Plan: &[Store::Workflow::Step::Type],

	Context: &Context,
) -> (Vec<Store::Workflow::Step::Type>, Result<(), String>) {
	#[cfg(feature = "Reactor")]
	{
		if crate::Build::Coordinator::Entry::Requested::Fn() {
			if let Some(Outcome) =
				crate::Build::Coordinator::Wiring::Run_Export::Fn(Plan, Context)
			{
				return Outcome;
			}
		}
	}

	crate::Build::Driver::Procedure::Run::Fn(
		Plan,
		Context,
		Handler_For,
		"export",
	)
}

use crate::Build::Driver::{
	Export::{
		Contract::Context::ContractContextRowType as Context,
		Hook::Build::Fn as Build,
		Pipeline::Handler_For::Fn as Handler_For,
	},
	Procedure::Outcome::ProcedureOutcomeRow as Outcome,
};
use self::Fn as Run;
