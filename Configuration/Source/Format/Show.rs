//! # Format::Show: render a run as the lines the verb prints
//!
//! ## Contract
//!
//! - `Fn(&Report::Struct, bool)`: print one `kind` count line per pass in
//!   `Order`, then when `Report.Outcomes` is non-empty print `changed` and
//!   `skipped` totals and, when `Detailed`, one `write` line per changed path.
//! - `MUST` print a count for all six passes in the fixed `Order` (mechanism:
//!   loop over `Order`).
//! - `MUST` name each pass with the clap value name `--Only` accepts
//!   (mechanism: `Name` calls `to_possible_value().get_name()`).
//! - `MUST NOT` print per-file rows when `Detailed` is false (mechanism: `match
//!   Detailed` false arm).
//! - Refuses a second name table or a judgement about the run (mechanism: every
//!   line is derived from `Report` and `Kind`).
//!
//! ## Limits
//!
//! - Does not print totals when `Report.Outcomes` is empty, even if `Detailed`
//!   is true.
//! - Does not count external program work; only `Report.Outcomes` (native
//!   passes) are counted.
//! - Does not buffer or return output; lines go to stdout.
//!
//! Because: a real run over a formatted tree rewrites hundreds of files, so
//! rows print only when asked for while the totals answer a clean run.
//!
//! Implementation detail: `Order`, `Tally` and `Name` are the renderer's own,
//! used only by `Fn`.

use clap::ValueEnum;

use crate::Format::{Kind, Report, Target};

/// The order the per-pass counts print in.
const Order:[Kind::Enum; 6] = [
	Kind::Enum::Dos2Unix,

	Kind::Enum::Shell,

	Kind::Enum::Markdown,

	Kind::Enum::Prettier,

	Kind::Enum::Python,

	Kind::Enum::Rust,
];

/// Render one run as the lines the verb prints.
///
/// `Detailed` names every rewritten file when outcomes are present. A dry
/// run passes `true`, and so does a run that is about to report a failure; a
/// clean run passes `false` and omits the per-file rows.
pub fn Fn(Report:&Report::Struct, Detailed:bool) {

	for Each in Order {
		println!("kind\t{}\t{}", Name(&Each), Tally(&Report.Targets, Each));
	}

	match Report.Outcomes.is_empty() {
		true => {},

		false => {
			match Detailed {
				true => {
					for Each in &Report.Outcomes {
						match Each.Changed {
							true => {
								println!("write\t{}", Each.Path.display())
							},

							false => {},
						}
					}
				},

				false => {},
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
