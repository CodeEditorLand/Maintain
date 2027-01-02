//! # Format::Model::Show: render a run as the lines the verb prints
//!
//! ## Contract
//!
//! - `Fn(&Report::ModelReportRow, bool)`: print one `kind` count line per pass
//!   in `Order::Const`, then when `Report.Outcomes` is non-empty print
//!   `changed` and `skipped` totals and, when `Detailed`, one `write` line per
//!   changed path.
//! - `MUST` print a count for all six passes in the fixed `Order::Const`
//!   (mechanism: loop over `Order::Const`).
//! - `MUST` name each pass with its declaration row name, the literal `--Only`
//!   accepts (mechanism: `Name::Fn` reads `Pass::Row().Name`, the same literal
//!   clap's `#[value(name)]` comes from).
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
//! Implementation detail: `Order::Const`, `Tally::Fn` and `Name::Fn` are the
//! renderer's own, used only by `Fn`.

mod Order;

mod Tally;

mod Name;

/// Render one run as the lines the verb prints.
///
/// `Detailed` names every rewritten file when outcomes are present. A dry
/// run passes `true`, and so does a run that is about to report a failure; a
/// clean run passes `false` and omits the per-file rows.
pub fn Fn(Report: &Report::ModelReportRow, Detailed: bool) {
	for Each in crate::Model::Show::Order::Const.iter() {
		println!(
			"kind\t{}\t{}",
			crate::Model::Show::Name::Fn(Each),
			crate::Model::Show::Tally::Fn(&Report.Targets, *Each)
		);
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

			println!(
				"changed\t{}",
				Report.Outcomes.iter().filter(|Each| Each.Changed).count()
			);

			println!(
				"skipped\t{}",
				Report.Outcomes.iter().filter(|Each| Each.Skipped).count()
			);
		},
	}
}

use crate::Model::Report;
