//! # Documentation::Render: build every rustdoc tree a pass covers
//!
//! ## What this is
//!
//! One `cargo doc --no-deps` per target, run in that target's directory with
//! `--target-dir Documentation/Rust` on the argv, then the tree's `_headers`
//! restored, and a pass or a failure per target.
//!
//! ## Why it exists
//!
//! The trees are published per Element, so the build has to run once per
//! Element, each in its own directory, with one target directory each. Doing
//! that by hand leaves no plan to review and no record of which crate failed;
//! doing it in one process means a failure is a line and the pass continues.
//!
//! ## What it refuses
//!
//! - A captured stream: the build owns the console for minutes, so it uses the
//!   streaming seam rather than printing nothing until it exits.
//! - A silent target directory: `--target-dir` is on the argv, so a crate's
//!   `Target` setting cannot redirect the output.
//! - A hidden failure: a non-zero exit is a `warn` line and a count, and the
//!   remaining targets still run.
//! - A header on a failed build: the policy is written only after a tree was
//!   produced.

use std::path::Path;

use crate::{
	Documentation::{Header, Scope, Tree},
	Runtime::{
		Error::Result::Type,
		Report::{self, Phase, Word},
	},
};

/// Build every covered tree, or print the plan.
pub fn Fn(LandRoot:&Path, Targets:&[Scope::Struct], DryRun:bool) -> Type<()> {
	Report::Line(
		Word::Note,
		&["documentation", &format!("{} trees", Targets.len())],
	);

	let mut Rendered = 0usize;

	let mut Failed = 0usize;

	for Target in Targets {
		Report::Detail(
			Word::Write,
			&[&Target.Name, Phase::Fn(DryRun, "would render", "rendering")],
		);

		match DryRun {
			true => continue,

			false => {},
		}

		let Args:[&str; 4] = ["doc", "--no-deps", "--target-dir", Tree::Path];

		let Code = crate::Runtime::Command::Stream::Fn(
			"cargo",
			&Args,
			&Target.Directory,
			&[],
		)?;

		match Code {
			0 => {
				Header::Fn(LandRoot, &Target.Directory)?;

				Rendered += 1;
			},

			Code => {
				Report::Warn(
					&Target.Name,
					Word::Fail,
					&format!("cargo doc exited {}", Code),
				);

				Failed += 1;
			},
		}
	}

	let RenderedText = Rendered.to_string();

	let FailedText = Failed.to_string();

	Report::Detail(
		Word::Done,
		&[&RenderedText, "rendered", &FailedText, "failed"],
	);

	Ok(())
}
