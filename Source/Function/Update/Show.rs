//=============================================================================//
// File Path: Element/Maintain/Source/Function/Update/Show.rs
//=============================================================================//
// Module: Show
//
// Brief Description: Render a plan as the lines the verb prints.
//
// WHY THIS EXISTS:
// ================
//
// A plan is a value, and `--dry-run` exists so that the value can be read
// without being carried out. That only holds if the printed plan is the
// same plan the apply would run, in the same order, with the same
// refusals - so the rendering lives beside the plan instead of inside the
// verb that happens to call it. Every line names the ecosystem it belongs
// to and the directory or file it touches, because one run covers the
// whole tree and an address is what makes a line actionable.
//
// WHAT IT REFUSES:
// ================
//
// - A count instead of the work: every action and every refusal is
//   printed, so a summary can never hide one.
// - A second ordering: the lines follow the plan, which is the order the
//   apply will use.
// - A judgement: the rendering reports the plan, it never re-decides it.
//=============================================================================//

use crate::Interface::{
	Manifest::Kind::Kind,
	Plan::{Action::Action, Plan::Plan},
};

/// Render one plan as the lines the verb prints.
pub fn Fn(Plan:&Plan) {
	println!("{}", Plan.Summary);

	for Each in &Plan.Actions {
		match Each {
			Action::Command {
				Ecosystem,
				Label,
				Cwd,
				..
			} => println!(
				"  {}\tcommand\t{}\t{}",
				Word(Ecosystem),
				Label,
				Cwd.display()
			),

			Action::Write {
				Ecosystem,
				Label,
				File,
				..
			} => println!(
				"  {}\twrite\t{}\t{}",
				Word(Ecosystem),
				Label,
				File.display()
			),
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
fn Word(Kind:&Kind) -> &'static str {
	match Kind {
		Kind::Cargo => "cargo",

		Kind::NPM => "npm",

		Kind::Python => "python",
	}
}
