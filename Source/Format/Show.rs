//! # Format::Show: render a run as the lines the verb prints
//!
//! ## What this is
//!
//! The renderer: the target count of each pass, then the file every native
//! pass rewrote, then the two totals.
//!
//! ## Why it exists
//!
//! `--DryRun` exists so the list can be read without being worked through,
//! and that only holds if the printed list is the list the run would use.
//! The renderer therefore derives every line from the report: the target
//! count of each pass, then the file every native pass rewrote, then the
//! totals. A reader can run the same command without the flag and see the
//! same set of files under the same six names.
//!
//! The count is printed for every pass, including the ones a run does not
//! touch, because a zero is an answer: it says the tree holds no file of
//! that kind, which is a different fact from a pass that was not asked to
//! run.
//!
//! ## What it refuses
//!
//! - A summary instead of the rows: every rewritten file is named, so a total
//!   can never hide one.
//! - A second name table: the word a line prints for a pass is the word
//!   `--Only` accepts, so the two cannot drift apart.
//! - A judgement: the rendering reports the run, it never re-decides it.
//!
//! Implementation detail: `Order`, `Tally` and `Name` are the renderer's
//! own, used only by `Fn`.

use clap::ValueEnum;

use crate::Format::{Kind, Report, Target};

/// The order the counts print in: the order a run performs the passes.
const Order:[Kind::Enum; 6] = [
	Kind::Enum::Dos2Unix,
	Kind::Enum::Shell,
	Kind::Enum::Markdown,
	Kind::Enum::Prettier,
	Kind::Enum::Python,
	Kind::Enum::Rust,
];

/// Render one run as the lines the verb prints.
pub fn Fn(Report:&Report::Struct) {
	for Each in Order {
		println!("kind\t{}\t{}", Name(&Each), Tally(&Report.Targets, Each));
	}

	match Report.Outcomes.is_empty() {
		true => {},

		false => {
			for Each in &Report.Outcomes {
				match Each.Changed {
					true => println!("write\t{}", Each.Path.display()),

					false => {},
				}
			}

			let Changed =
				Report.Outcomes.iter().filter(|Each| Each.Changed).count();

			let Skipped =
				Report.Outcomes.iter().filter(|Each| Each.Skipped).count();

			println!("changed\t{}", Changed);

			println!("skipped\t{}", Skipped);
		},
	}
}

/// How many targets one pass has.
fn Tally(Targets:&[Target::Struct], Pass:Kind::Enum) -> usize {
	Targets.iter().filter(|Each| Each.Kind == Pass).count()
}

/// The word a line prints for one pass: the word `--Only` accepts.
fn Name(Pass:&Kind::Enum) -> String {
	match Pass.to_possible_value() {
		Some(Each) => Each.get_name().to_string(),

		None => String::new(),
	}
}
