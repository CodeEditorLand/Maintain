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
//! The targets are independent - one directory each, one target directory
//! each - so the pass runs several at once, bounded well below the core count
//! because every `cargo doc` starts compiler processes of its own. The
//! aggregate tree is the whole workspace, which is the union of every Element
//! tree, so it runs alone and last rather than compiling the same crates
//! beside the trees that already do.
//!
//! ## What it refuses
//!
//! - An interleaved console: a build's own output is captured and printed as
//!   one block in plan order, because several builds cannot share one console
//!   without writing over each other. Those lines are the child's words, not
//!   this pass's records, so they are printed as they came.
//! - A silent target directory: `--target-dir` is on the argv, so a crate's
//!   `Target` setting cannot redirect the output.
//! - A hidden failure: a non-zero exit is a `warn` line and a count, and the
//!   remaining targets still run.
//! - A header on a failed build: the policy is written only after a tree was
//!   produced.
//! - A tree that keeps a crate the source no longer has: the output directory
//!   is removed before the build, so a renamed or deleted crate cannot leave a
//!   page set behind that nothing regenerates.
//!
//! Implementation detail: `Build::Fn`, `Outcome::Struct`, `Split::Fn`,
//! `Shown::Fn` and `Clean::Fn` are the five steps of that one pass.

mod Within;

mod Aggregate;

mod Outcome;

mod Split;

mod Build;

mod Shown;

mod Clean;

/// Build every covered tree, or print the plan.
pub fn Fn(LandRoot:&Path, Targets:&[Scope::Struct], DryRun:bool) -> Type<()> {
	Report::Line(
		Word::Note,
		&["documentation", &format!("{} trees", Targets.len())],
	);

	for Target in Targets {
		Report::Detail(
			Word::Write,
			&[&Target.Name, Phase::Fn(DryRun, "would render", "rendering")],
		);
	}

	match DryRun {
		true => {
			Report::Detail(Word::Done, &["0", "rendered", "0", "failed"]);

			return Ok(());
		},

		false => {},
	}

	let (Elements, Alone) = crate::Documentation::Render::Split::Fn(Targets);

	let Root = LandRoot.to_path_buf();

	let mut Done = Pool::Blocking::Within::Fn(
		Elements,
		Arc::new(move |Target:&Scope::Struct| {
			crate::Documentation::Render::Build::Fn(&Root, Target)
		}),
		crate::Documentation::Render::Within::Const,
	)?;

	match Alone {
		Some(Target) => {
			let Root = LandRoot.to_path_buf();

			let mut Last = Pool::Blocking::Within::Fn(
				vec![Target],
				Arc::new(move |Target:&Scope::Struct| {
					crate::Documentation::Render::Build::Fn(&Root, Target)
				}),
				1,
			)?;

			Done.append(&mut Last);
		},

		None => {},
	}

	let (Rendered, Failed) = crate::Documentation::Render::Shown::Fn(&Done);

	let RenderedText = Rendered.to_string();

	let FailedText = Failed.to_string();

	Report::Detail(
		Word::Done,
		&[&RenderedText, "rendered", &FailedText, "failed"],
	);

	Ok(())
}

use std::{path::Path, sync::Arc};

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Documentation::{Header, Scope, Tree},
};
use ::Runtime::{
		Command::Run,
		Pool,
		Report::{self, Phase},
	};
