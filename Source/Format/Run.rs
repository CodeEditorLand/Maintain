//! # Format::Run: the `Format` verb, one pass over the whole tree
//!
//! ## What this is
//!
//! The dispatcher: the walk, the `--Only` filter, the two native passes,
//! the four programs, and the renderer, in the order they run.
//!
//! ## Why it exists
//!
//! The pass is five questions asked of the same list: which files are
//! there, which pass owns each one, what the two rules written in Rust do
//! to them, what the four programs do to them, and what the run reports.
//! Putting the order in one place means `--DryRun` and `--Only` are
//! honoured once for every pass instead of being re-implemented per pass,
//! and it means a new formatter is one module and one table row rather than
//! a second entry point.
//!
//! The order is the ported one, and it is not arbitrary. The line ending is
//! normalised first, because a program that reads a file with a carriage
//! return may write it back. Markdown tables follow, before Prettier sees a
//! Markdown file's prose. The four programs run last, each over the files
//! it owns, so no program is handed a language it does not own.
//!
//! The targets are built once and filtered once. `--Only` therefore
//! selects from a finished list rather than re-walking the tree, which is
//! also why a dry run and the run it describes can never disagree about the
//! set.
//!
//! ## What it refuses
//!
//! - Its own root: the caller resolves it, so every pass reads the same one.
//! - A pass that aborts the run: a program that dislikes one file reports it
//!   and the remaining passes still run, because a formatter that stops at the
//!   first unparsable file formats nothing at all.
//! - A dry run that writes: the branch that would run a pass is the branch that
//!   prints the list and returns.
//! - A second spawn site: every program below reaches `Runtime::Command`.
//!
//! Implementation detail: `Filter`, `Native`, `External` and `Collect` are
//! the three steps of one run, used only by `Fn`.

use std::path::{Path, PathBuf};

use crate::{
	Format::{
		Kind,
		LineEnding,
		Markdown,
		Outcome,
		Python,
		Report,
		Rust,
		Shell,
		Show,
		Target,
		Tree,
		TypeScript,
	},
	Runtime::Error::Result::Type,
};

/// Format one tree, or print what a run would cover.
pub fn Fn(
	LandRoot:&Path,
	Only:Option<Vec<Kind::Enum>>,
	DryRun:bool,
) -> Type<()> {
	let mut Targets = Tree::Fn(LandRoot)?;

	Filter(&mut Targets, Only.as_deref());

	let mut Report = Report::Struct { Targets, Outcomes:Vec::new() };

	match DryRun {
		true => {
			Show::Fn(&Report);

			Ok(())
		},

		false => {
			let Outcomes = Native(&Report.Targets)?;

			External(LandRoot, &Report.Targets)?;

			Report.Outcomes = Outcomes;

			Show::Fn(&Report);

			Ok(())
		},
	}
}

/// Keep only the passes `--Only` names, or every pass when it names none.
fn Filter(Targets:&mut Vec<Target::Struct>, Only:Option<&[Kind::Enum]>) {
	let Some(Only) = Only else {
		return;
	};

	Targets.retain(|Each| Only.contains(&Each.Kind));
}

/// Run the two passes that write in Rust, one file at a time.
fn Native(Targets:&[Target::Struct]) -> Type<Vec<Outcome::Struct>> {
	let mut Outcomes:Vec<Outcome::Struct> = Vec::new();

	for Each in Targets {
		let Done = match Each.Kind {
			Kind::Enum::Dos2Unix => LineEnding::Fn(Each)?,

			Kind::Enum::Markdown => Markdown::Fn(Each)?,

			_ => continue,
		};

		Outcomes.push(Done);
	}

	Ok(Outcomes)
}

/// Hand each file to the program that owns its language.
fn External(LandRoot:&Path, Targets:&[Target::Struct]) -> Type<()> {
	let Shells = Collect(Targets, Kind::Enum::Shell);
	let Scripts = Collect(Targets, Kind::Enum::Prettier);
	let Pythons = Collect(Targets, Kind::Enum::Python);
	let Crates = Collect(Targets, Kind::Enum::Rust);

	Shell::Fn(LandRoot, &Shells)?;
	TypeScript::Fn(LandRoot, &Scripts)?;
	Python::Fn(LandRoot, &Pythons)?;

	Rust::Fn(LandRoot, &Crates)
}

/// The paths of one pass, in walk order.
fn Collect(Targets:&[Target::Struct], Pass:Kind::Enum) -> Vec<PathBuf> {
	let mut Out:Vec<PathBuf> = Vec::new();

	for Each in Targets {
		if Each.Kind == Pass {
			Out.push(Each.Path.clone());
		}
	}

	Out
}
