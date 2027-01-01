//! # Update::Execution::Apply::Carry::Tail: Print the last lines a failing program wrote.

/// Print the last lines a failing program wrote.
pub(crate) fn Fn(Done: &Output::CommandOutputRow) {
	let Lines: Vec<&str> =
		Done.Stdout.lines().chain(Done.Stderr.lines()).collect();

	let Skip = Lines.len().saturating_sub(20);

	for Each in &Lines[Skip..] {
		println!("{}", Each);
	}
}

use ::Runtime::Command::Output;
use ::Manifest::Kind;

use crate::Update::Planning::Plan::PlanningPlanRow;
