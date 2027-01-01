//! # Update::Execution::Apply::Carry::Report: Print what the run did, and what it could not.

/// Print what the run did, and what it could not.
pub(crate) fn Fn(Out:&Outcome::RunOutcomeRowType) {

	let Failed = match &Out.Failed {
		Some(Label) => Label.as_str(),

		None => "none",
	};

	println!(
		"ran {}\twritten {}\tskipped {}\tfailed {}",

		Out.Ran.len(),

		Out.Written.len(),

		Out.Skipped.len(),

		Failed
	);

	for Each in &Out.Skipped {
		println!("  skipped\t{}", Each);
	}
}

use ::Manifest::Kind;

use crate::Update::Planning::Plan::{
	Run::Outcome,
	PlanningPlanRow,
};
