//! # Scenario::Runner::Entry::Run_Steps: Execute the declared steps of one resolved scenario into a finalized report.
//!
//! ## Contract
//!
//! - `Fn`: Execute the declared steps of one resolved scenario into a finalized
//!   report.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Entry`; the parent module owns the shared
//!   contract.

/// Execute the declared steps of one resolved scenario into a finalized report.
pub(in crate::Runner) fn Fn(
	Land_Root: &Path,

	Definition: &Definition,

	DryRun: bool,

	Overrides: &BBTreeMap<String, String>,
) -> Result<Run_Result, String> {
	let Context = Context::New(Land_Root, DryRun, Overrides.clone());

	let Started_At = Instant::now();

	let mut Report = Report::Create(Definition, Definition.Metadata.clone());

	Report.Started_At = Some(Timestamp());

	let mut State =
		State::New(Report.Generated_At.clone(), Definition.ID.clone());

	for Step in &Definition.Steps {
		let Step_Started = Instant::now();

		let Title = Step.Title.clone().unwrap_or_else(|| Step.ID.clone());

		let Expect = Step.Expect.as_deref().unwrap_or("pass");

		let Outcome = if Expect == "skip" {
			Skip(String::from("expected skip"))
		} else {
			let Outcome = Execute(Step, &Context, &mut State);

			if Expect == "fail" {
				match Outcome.Status {
					Status::Pass => {
						Fail(format!(
							"expected failure: {}",
							Outcome.Detail.unwrap_or_default()
						))
					},

					Status::Fail => {
						Pass(format!(
							"expected failure: {}",
							Outcome.Detail.unwrap_or_default()
						))
					},

					_ => Outcome,
				}
			} else {
				Outcome
			}
		};

		Report::Record(
			&mut Report,
			Step_Result {
				ID: Step.ID.clone(),

				Area: Step.Area.clone(),

				Title,

				Status: Outcome.Status,

				Duration_Milliseconds: Step_Started.elapsed().as_millis()
					as u64,

				Detail: Outcome.Detail,

				Error: Outcome.Error,
			},
		);
	}

	if !State.Outcomes.is_empty() {
		State.Artifacts.insert(
			String::from("outcomes"),
			serde_json::to_value(&State.Outcomes).unwrap_or(Value::Null),
		);
	}

	State.Cleanup();

	let Artifacts = std::mem::take(&mut State.Artifacts);

	Report::Finalize(&mut Report, Started_At.elapsed().as_millis() as u64);

	Ok(Run_Result { Report, Artifacts })
}

use std::{path::Path, time::Instant};

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use crate::{
	Model::{Definition, Status},
	Report,
	Report::{Step_Result, Timestamp},
	Runner::{
		Context::Struct as Context,
		Execute::Fn::Fn as Execute,
		Outcome::{Fail::Fn as Fail, Pass::Fn as Pass, Skip::Fn as Skip},
		RunResult::Struct as Run_Result,
		State::Struct as State,
	},
};
