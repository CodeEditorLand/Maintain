//! # Update::Execution::Show: render a plan as the lines the verb prints
//!
//! ## Contract
//!
//! - `Fn(Plan:&Struct)`: print the plan's summary, then every action in plan
//!   order, then every refusal and every note.
//! - `Word(&Kind::Enum) -> &'static str`: the printed word for one ecosystem
//!   (`cargo`, `npm` or `python`).
//! - `MUST` print every action, refusal and note rather than a count
//!   (mechanism: one loop over each stored list).
//! - `MUST NOT` reorder or re-decide the plan (mechanism: iterates the stored
//!   `Actions`, `Refusals` and `Notes` without filtering or sorting).
//!
//! ## Limits
//!
//! - Does not write or apply anything; it only prints to stdout.
//! - Does not judge or modify the plan.
//! - Refusal and note lines carry no ecosystem word; only actions do.
//!
//! Implementation detail: `Plan::Word::Fn` is used by `Fn` alone, and it is the
//! one place an ecosystem's printed spelling lives.

pub mod Plan;

/// Render one plan as the lines the verb prints.
pub fn Fn(Plan:&PlanningPlanRow) {

	println!("{}", Plan.Summary);

	for Each in &Plan.Actions {
		match Each {
			Action::ModelActionEnum::Command { Ecosystem, Label, CWD, .. } => {
				println!(
					"  {}\tcommand\t{}\t{}",

					crate::Update::Execution::Show::Plan::Word::Fn(Ecosystem),

					Label,

					CWD.display()
				)
			},

			Action::ModelActionEnum::Write { Ecosystem, Label, File, .. } => {
				println!(
					"  {}\twrite\t{}\t{}",

					crate::Update::Execution::Show::Plan::Word::Fn(Ecosystem),

					Label,

					File.display()
				)
			},
		}
	}

	for Each in &Plan.Refusals {
		println!(
			"  refuse\t{}\t{}\t{}",

			Each.Name,

			Each.Reason,

			Each.File.display()
		);
	}

	for Each in &Plan.Notes {
		println!("  note\t{}", Each.Text);
	}
}

use ::Manifest::Kind;

use crate::{
	Update::Planning::Plan::{Model::Action, PlanningPlanRow},
};
