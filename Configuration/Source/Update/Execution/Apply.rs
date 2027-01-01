//! # Update::Execution::Apply: carry out a plan, in order, once
//!
//! ## Contract
//!
//! - `Fn(<Plan>) -> Type<Outcome::Struct>`: runs every `Command` action in plan
//!   order, stops at the first failing command, then applies every
//!   `Carry::Write::Fn` action and prints the report.
//! - `MUST` keep the plan's order: all commands first, then all writes
//!   (mechanism: two sequential loops over `Plan.Actions`).
//! - `MUST` re-read each manifest before editing it, never trusting a
//!   planning-time copy (mechanism: `Carry::Write::Fn` calls
//!   `Cargo::Fn`/`NPM::Fn` per action).
//! - `MUST` route every program through `Runtime::Command::Run::Fn` (mechanism:
//!   single call site in `Carry::Run::Fn`).
//! - Refuses a command failure: sets `Outcome.Failed` to its label, prints its
//!   last lines and returns the partial outcome (mechanism: `match` on
//!   `Done.Code`).
//! - Refuses a write that cannot land: records it in `Outcome.Skipped` with the
//!   reason (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not undo writes already applied when a command fails; the partial
//!   outcome is returned.
//! - Does not write Python manifests; a Python write is recorded as skipped
//!   ("report only").
//! - Does not fail the verb on a non-zero command exit; `Fn` returns
//!   `Ok(Outcome)` with `Failed` set.
//!
//! Implementation detail: `Carry::Run::Fn`, `Carry::Write::Fn`,
//! `Carry::Tail::Fn` and `Carry::Report::Fn` are used by `Fn` alone, and each
//! names one step of the sequence.

pub mod Carry;

/// Run every command of a plan, then every write.
///
/// # Errors
///
/// Returns `Err` when a command cannot be started or a manifest writer or
/// parser fails through `?`.
pub fn Fn(
	Plan: &PlanningPlanRow,
) -> ErrorResultType<Outcome::RunOutcomeRowType> {
	let mut Out = Outcome::RunOutcomeRowType {
		Failed: None,

		Ran: Vec::new(),

		Skipped: Vec::new(),

		Written: Vec::new(),
	};

	for Each in &Plan.Actions {
		match Each {
			Action::ModelActionEnum::Command {
				Label,

				Program,

				Args,

				CWD,
				..
			} => {
				if !crate::Update::Execution::Apply::Carry::Run::Fn(
					Label, Program, Args, CWD, &mut Out,
				)? {
					crate::Update::Execution::Apply::Carry::Report::Fn(&Out);

					return Ok(Out);
				}
			},

			Action::ModelActionEnum::Write { .. } => {},
		}
	}

	for Each in &Plan.Actions {
		match Each {
			Action::ModelActionEnum::Write {
				Ecosystem,

				File,

				Section,

				Name,

				To,

				Exact,
				..
			} => {
				crate::Update::Execution::Apply::Carry::Write::Fn(
					Ecosystem, File, Section, Name, To, *Exact, &mut Out,
				)?
			},

			Action::ModelActionEnum::Command { .. } => {},
		}
	}

	crate::Update::Execution::Apply::Carry::Report::Fn(&Out);

	Ok(Out)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Manifest::{Cargo, Kind, NPM};

use crate::Update::Planning::Plan::{
	Model::Action,
	PlanningPlanRow,
	Run::Outcome,
};
