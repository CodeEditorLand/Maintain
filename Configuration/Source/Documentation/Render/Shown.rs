//! # Documentation::Render::Shown: Print one block per tree, in plan order, and count what each was.
//!
//! ## Contract
//!
//! - `Fn`: Print one block per tree, in plan order, and count what each was.
//!
//! ## Limits
//!
//! - One leaf of `Documentation::Render`; the parent module owns the shared
//!   contract.

/// Print one block per tree, in plan order, and count what each was.
pub fn Fn(
	Done:&[crate::Documentation::Render::Outcome::Struct],
) -> (usize, usize) {
	let mut Rendered = 0usize;

	let mut Failed = 0usize;

	for Each in Done {
		for Line in Each.Stdout.lines().chain(Each.Stderr.lines()) {
			println!("\t{}", Line);
		}

		match Each.Code {
			0 => {
				Report::Detail(Word::Write, &[&Each.Name, "rendered"]);

				Rendered += 1;
			},

			Code => {
				Report::Warn(
					&Each.Name,
					Word::Fail,
					&format!("cargo doc exited {}", Code),
				);

				Failed += 1;
			},
		}
	}

	(Rendered, Failed)
}

use ::Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::Report;
