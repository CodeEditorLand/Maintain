//! # Scenario::Runner::Execute::Log::LogAnalyze: analyze the located extension host log against expected counts
//!
//! ## Contract
//!
//! - `Fn`: Uses the stored summary or locates the log, compares
//!   `expect_present`, `expect_error_lines`, `expect_failed_activations` and
//!   `expect_git_errors`, records the summary observation and applies the
//!   optional typed assertions.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Log`; the parent module owns the
//!   shared contract.

/// Analyze the located extension host log against expected counts.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	let Summary = if let Some(Summary) = State.Summary.clone() {
		Summary
	} else {
		match Locate_Log(Step, Context, State) {
			Ok(Summary) => Summary,

			Err(Error_Text) => return Error(Error_Text),
		}
	};

	let mut Mismatches: Vec<String> = Vec::new();

	let Expect_Present =
		Arg_Or(Step, Context, "expect_present", "true");

	if Expect_Present == "true" && !Summary.Present {
		Mismatches.push(String::from("expected a present log"));
	}

	if Expect_Present == "false" && Summary.Present {
		Mismatches.push(String::from("expected no log"));
	}

	let Compare =
		|Key: &str, Actual: usize, Mismatches: &mut Vec<String>| {
			if let Some(Expected) = Arg(Step, Context, Key) {
				if Expected.parse::<usize>().ok() != Some(Actual) {
					Mismatches.push(format!(
						"{Key}: expected {Expected}, found {Actual}"
					));
				}
			}
		};

	Compare(
		"expect_error_lines",
		Summary.Error_Line_Count,
		&mut Mismatches,
	);

	Compare(
		"expect_failed_activations",
		Summary.Failed_Activation_Count,
		&mut Mismatches,
	);

	Compare(
		"expect_git_errors",
		Summary.Git_Error_Line_Count,
		&mut Mismatches,
	);

	let Detail = serde_json::to_string(&Summary)
		.unwrap_or_else(|_| String::from("{}"));

	let Summary_Value =
		serde_json::to_value(&Summary).unwrap_or(Value::Null);

	let Name = Arg_Or(Step, Context, "name", &Step.ID);

	State.Observations.insert(Name.clone(), Summary_Value.clone());

	let Base = Mismatches.is_empty();

	let Detail = if Base {
		Detail
	} else {
		format!("{}; {Detail}", Mismatches.join("; "))
	};

	Apply_Assertions(
		Step,
		Context,
		State,
		&Summary_Value,
		Some(&Name),
		Base,
		&Detail,
	)
}

use serde_json::Value;

use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Error::Fn as Error;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Assertion::Apply::Fn as Apply_Assertions;
use crate::Runner::Step::Input::Argument::Fn as Arg;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
use crate::Runner::Step::Locate_Log::Fn as Locate_Log;
