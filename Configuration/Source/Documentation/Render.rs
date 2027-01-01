//! # Documentation::Render: build every covered rustdoc tree incrementally
//!
//! ## What this is
//!
//! One `cargo doc --no-deps` per Element target, run in that target's
//! directory with `--target-dir Documentation/Rust` on the argv, then the
//! tree's `_headers` restored, and a pass or a failure per target. Each tree
//! is keyed by the content digest of its own inputs (`Input`) through the
//! shared content-addressed stage cache (`Step` over `Hosted::Stage::Cache`),
//! so an unchanged tree is skipped with `Hit`/`Current` and a changed input
//! misses with the recorded why-rebuilt reason. The aggregate tree is a cheap
//! index page over the per-Element trees (`Aggregate`) instead of a redundant
//! whole-workspace `cargo doc`.
//!
//! ## Why it exists
//!
//! The trees are published per Element, so the build has to run once per
//! Element, each in its own directory, with one target directory each. Doing
//! that by hand leaves no plan to review and no record of which crate failed;
//! doing it in one process means a failure is a line and the pass continues.
//! Rebuilding every tree on every pass repeats work whose inputs did not
//! change, so each tree is content-addressed and reused until its inputs,
//! rustdoc version or `_headers` policy change.
//!
//! The targets are independent - one directory each, one target directory
//! each - so the pass plans every tree first, schedules only the affected
//! trees on bounded blocking lanes sized by measured memory
//! (`Within::Fn` over `Hosted::Execution::Worker`), and leaves current trees
//! unscheduled. The aggregate tree is the whole workspace's per-Element
//! union, so it is generated alone and last from the per-tree outputs rather
//! than compiling the same crates again.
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
//! - A stale reuse: a hit requires the full content-addressed key and the
//!   recorded doc tree digest to be current, and the key includes the active
//!   rustdoc version and `_headers` policy bytes.
//! - A redundant crate render: within one target-dir each crate is keyed by its
//!   own semantic source digest (`Crate`), only missed crates are handed to
//!   cargo, unchanged crate and shared outputs are restored from the verified
//!   target-dir cache, and rendered item pages are indexed per item by semantic
//!   source digest (`Item`).
//!
//! Implementation detail: `Input`, `Identity`, `Plan`, `Step`, `Schedule`,
//! `Within`, `Build`, `Crate`, `Item`, `Aggregate`, `Outcome`, `Split`,
//! `Shown` and `Clean` are the steps of that one pass.

pub mod Aggregate;

pub mod Crate;

pub mod Gc;

pub mod Input;

pub mod Item;

pub mod Outcome;

pub mod Plan;

pub mod Schedule;

pub mod Step;

pub mod Within;

mod Identity;

pub mod Location;

mod Split;

mod Build;

mod Shown;

mod Clean;

/// Build every covered tree incrementally, or print the plan.
pub fn Fn(
	LandRoot: &Path,
	Targets: &[DocumentationScope],
	DryRun: bool,
) -> ErrorResultType<()> {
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

	let Active = ::DocumentationCore::Active::Fn()?;

	let (Elements, Alone) = crate::Documentation::Render::Split::Fn(Targets);

	let mut Done = crate::Documentation::Render::Schedule::Fn(
		LandRoot,
		&Active,
		&Elements,
		crate::Documentation::Render::Build::Fn,
	)?;

	match Alone {
		Some(Target) => {
			let Input =
				crate::Documentation::Render::Aggregate::Input(LandRoot)?;

			let Decision = crate::Documentation::Render::Step::Plan(
				LandRoot, &Target, &Active, &Input,
			)?;

			let Outcome = crate::Documentation::Render::Step::Finish(
				LandRoot,
				&Target,
				Decision,
				|Build_Root, Build_Target| {
					crate::Documentation::Render::Aggregate::Build(
						Build_Root,
						Build_Target,
						&Active,
					)
				},
			)?;

			Done.push(Outcome);
		},

		None => {},
	}

	// Automatic tamper repair and bounded publish-manifest GC after the pass.
	for Target in Targets {
		if Done.iter().any(|Each| Each.Name == Target.Name && Each.Code == 0) {
			let _ =
				crate::Documentation::Render::Repair(LandRoot, Target, &Active);
		}
	}

	let Covered: Vec<String> =
		::DocumentationCore::Scope::Resolve::Fn(LandRoot, &[])?
			.iter()
			.map(|Each| Each.Name.clone())
			.collect();

	let _ = crate::Documentation::Render::Gc::Fn(LandRoot, &Covered)?;

	let _ = Hosted::Scan::Cache::Collect_After_Write(LandRoot);

	let (Rendered, Skipped, Failed) =
		crate::Documentation::Render::Shown::Fn(&Done);

	let RenderedText = Rendered.to_string();

	let SkippedText = Skipped.to_string();

	let FailedText = Failed.to_string();

	Report::Detail(
		Word::Done,
		&[
			&RenderedText,
			"rendered",
			&SkippedText,
			"skipped",
			&FailedText,
			"failed",
		],
	);

	Ok(())
}

/// Repair one tree's publish tamper or incomplete shared metadata through the
/// normal tree builder.
pub fn Repair(
	LandRoot: &Path,
	Target: &DocumentationScope,
	Active: &str,
) -> ErrorResultType<crate::Documentation::Publish::Repair::Outcome> {
	match Target.Name == crate::Documentation::Render::Aggregate::Const {
		true => {
			crate::Documentation::Publish::Repair::Fn(
				LandRoot,
				Target,
				|Build_Root, Build_Target| {
					crate::Documentation::Render::Aggregate::Build(
						Build_Root,
						Build_Target,
						Active,
					)
				},
			)
		},

		false => {
			crate::Documentation::Publish::Repair::Fn(
				LandRoot,
				Target,
				crate::Documentation::Render::Build::Fn,
			)
		},
	}
}

use std::path::Path;

use Evidential::Record::Word::Enum::RecordWord as Word;
use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::{Report, Report::Phase};
use ::DocumentationCore::Scope::DocumentationScope;
