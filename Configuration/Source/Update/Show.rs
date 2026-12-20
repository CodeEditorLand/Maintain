//! # Update::Show: render a plan as the lines the verb prints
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
//! Implementation detail: `Word` is used by `Fn` alone, and it is the one
//! place an ecosystem's printed spelling lives.

use crate::{
	Manifest::Kind,
	Update::Plan::{Action, Struct},
};

/// Render one plan as the lines the verb prints.
pub fn Fn(Plan:&Struct) {

	println!("{}", Plan.Summary);

	for Each in &Plan.Actions {
		match Each {
			Action::Enum::Command { Ecosystem, Label, Cwd, .. } => {
				println!(
					"  {}\tcommand\t{}\t{}",

					Word(Ecosystem),

					Label,

					Cwd.display()
				)
			},

			Action::Enum::Write { Ecosystem, Label, File, .. } => {
				println!(
					"  {}\twrite\t{}\t{}",

					Word(Ecosystem),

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

/// The word a plan prints for one ecosystem.
fn Word(Kind:&Kind::Enum) -> &'static str {

	match Kind {
		Kind::Enum::Cargo => "cargo",

		Kind::Enum::NPM => "npm",

		Kind::Enum::Python => "python",
	}
}
