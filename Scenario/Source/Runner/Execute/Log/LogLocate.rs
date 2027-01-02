//! # Scenario::Runner::Execute::Log::LogLocate: locate the extension host log and record its summary
//!
//! ## Contract
//!
//! - `Fn`: Runs `Locate_Log` with the `explicit_path`/`logs_directory`
//!   arguments, stores the located log and summary and passes with the summary
//!   JSON.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Log`; the parent module owns the
//!   shared contract.

/// Locate the extension host log and record its summary.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	match Locate_Log(Step, Context, State) {
		Ok(Summary) => {
			Pass(
				serde_json::to_string(&Summary)
					.unwrap_or_else(|_| String::from("{}")),
			)
		},

		Err(Error_Text) => Error(Error_Text),
	}
}

use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Error::Fn as Error;
use crate::Runner::Outcome::Pass::Fn as Pass;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Locate_Log::Fn as Locate_Log;
