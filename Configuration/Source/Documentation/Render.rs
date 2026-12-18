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
//! Implementation detail: `Build`, `Outcome`, `Split`, `Shown` and `Clean` are
//! the five steps of that one pass.

use std::{path::Path, sync::Arc};

use ::Evidential::Word;

use crate::{
	Documentation::{Header, Scope, Tree},
	Runtime::{
		Command::Run,
		Error::Result::Type,
		Pool,
		Report::{self, Phase},
	},
};

/// How many trees one render builds at once.
///
/// Each `cargo doc` is a full dependency build in its own target directory and
/// starts several compiler processes of its own, so the bound is the machine's
/// cores divided by that fan-out rather than the core count itself.
const Within:usize = 4;

/// The workspace tree, which is every other tree's union and so runs alone.
const Aggregate:&str = "aggregate";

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

	let (Elements, Alone) = Split(Targets);

	let Root = LandRoot.to_path_buf();

	let mut Done = Pool::Within(
		Elements,
		Arc::new(move |Target:&Scope::Struct| Build(&Root, Target)),
		Within,
	)?;

	match Alone {
		Some(Target) => {
			let Root = LandRoot.to_path_buf();

			let mut Last = Pool::Within(
				vec![Target],
				Arc::new(move |Target:&Scope::Struct| Build(&Root, Target)),
				1,
			)?;

			Done.append(&mut Last);
		},

		None => {},
	}

	let (Rendered, Failed) = Shown(&Done);

	let RenderedText = Rendered.to_string();

	let FailedText = Failed.to_string();

	Report::Detail(
		Word::Done,
		&[&RenderedText, "rendered", &FailedText, "failed"],
	);

	Ok(())
}

/// One tree's finished build: its name, its exit code and its own output.
struct Outcome {
	Name:String,

	Code:i32,

	Stdout:String,

	Stderr:String,
}

/// The Element trees, and the workspace tree when the pass covers it.
fn Split(
	Targets:&[Scope::Struct],
) -> (Vec<Scope::Struct>, Option<Scope::Struct>) {
	let mut Elements:Vec<Scope::Struct> = Vec::new();

	let mut Alone:Option<Scope::Struct> = None;

	for Each in Targets {
		match Each.Name.as_str() {
			Aggregate => Alone = Some(Each.clone()),

			_ => Elements.push(Each.clone()),
		}
	}

	(Elements, Alone)
}

/// One tree: its output directory removed, then one build.
fn Build(LandRoot:&Path, Target:&Scope::Struct) -> Type<Outcome> {
	Clean(&Target.Directory)?;

	let Args:[&str; 4] = ["doc", "--no-deps", "--target-dir", Tree::Path];

	let Done = Run::Fn("cargo", &Args, &Target.Directory)?;

	match Done.Code {
		0 => Header::Fn(LandRoot, &Target.Directory)?,

		_ => {},
	}

	Ok(Outcome {
		Name:Target.Name.clone(),

		Code:Done.Code,

		Stdout:Done.Stdout,

		Stderr:Done.Stderr,
	})
}

/// Print one block per tree, in plan order, and count what each was.
fn Shown(Done:&[Outcome]) -> (usize, usize) {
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

/// Remove one tree's output directory, so the build starts from nothing.
fn Clean(Directory:&Path) -> Type<()> {
	let Doc = Directory.join(Tree::Path).join("doc");

	match Doc.is_dir() {
		true => std::fs::remove_dir_all(&Doc)?,

		false => {},
	}

	Ok(())
}
