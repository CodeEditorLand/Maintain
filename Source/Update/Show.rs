
//! # Update::Show: render a plan as the lines the verb prints
//!
//! ## What this is
//!
//! The rendering of one plan: its summary line, every action in plan order,
//! every refusal, and every note.
//!
//! ## Why it exists
//!
//! A plan is a value, and `--DryRun` exists so that the value can be read
//! without being carried out. That only holds if the printed plan is the
//! same plan the apply would run, in the same order, with the same
//! refusals - so the rendering lives beside the plan instead of inside the
//! verb that happens to call it. Every line names the ecosystem it belongs
//! to and the directory or file it touches, because one run covers the whole
//! tree and an address is what makes a line actionable.
//!
//! ## What it refuses
//!
//! - A count instead of the work: every action and every refusal is
//!   printed, so a summary can never hide one.
//! - A second ordering: the lines follow the plan, which is the order the
//!   apply will use.
//! - A judgement: the rendering reports the plan, it never re-decides it.
//!
//! Implementation detail: `Word` is used by `Fn` alone, and it is the one
//! place an ecosystem's printed spelling lives.

use crate::Manifest::Kind;
use crate::Update::Plan::{Action, Struct};

/// Render one plan as the lines the verb prints.
pub fn Fn(Plan:&Struct) {
	println!("{}", Plan.Summary);

	for Each in &Plan.Actions {
		match Each {
			Action::Enum::Command {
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

			Action::Enum::Write {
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
fn Word(Kind:&Kind::Enum) -> &'static str {
	match Kind {
		Kind::Enum::Cargo => "cargo",

		Kind::Enum::NPM => "npm",

		Kind::Enum::Python => "python",
	}
}
