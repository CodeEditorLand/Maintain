//=============================================================================//
// File Path: Element/Maintain/Source/Function/Format/Run.rs
//=============================================================================//
// Module: Run
//
// Brief Description: The `format` verb: one pass over the whole tree.
//
// WHY THIS EXISTS:
// ================
//
// The pass is five questions asked of the same list: which files are there,
// which pass owns each one, what the two rules written in Rust do to them,
// what the four programs do to them, and what the run reports. Putting the
// order in one place means `--dry-run` and `--only` are honoured once for
// every pass instead of being re-implemented per pass, and it means a new
// formatter is one module and one table row rather than a second entry
// point.
//
// The order is the ported one, and it is not arbitrary. The line ending is
// normalised first, because a program that reads a file with a carriage
// return may write it back. Markdown tables follow, before Prettier sees a
// Markdown file's prose. The four programs run last, each over the files it
// owns, so no program is handed a language it does not own.
//
// The targets are built once and filtered once. `--only` therefore selects
// from a finished list rather than re-walking the tree, which is also why a
// dry run and the run it describes can never disagree about the set.
//
// WHAT IT REFUSES:
// ================
//
// - Its own root: the caller resolves it, so every pass reads the same one.
// - A pass that aborts the run: a program that dislikes one file reports it
//   and the remaining passes still run, because a formatter that stops at
//   the first unparsable file formats nothing at all.
// - A dry run that writes: the branch that would run a pass is the branch
//   that prints the list and returns.
// - A second spawn site: every program below reaches `Function::Command`.
//=============================================================================//

use std::path::{Path, PathBuf};

use crate::Interface::{
	Error::Result,
	Format::{
		Kind::Kind, Outcome::Outcome, Report::Report, Target::Target,
	},
};

use super::{
	LineEnding, Markdown, Python, Rust, Shell, Show, Tree, TypeScript,
};

/// Format one tree, or print what a run would cover.
pub fn Fn(LandRoot:&Path, Only:Option<Vec<Kind>>, DryRun:bool) -> Result<()> {
	let mut Targets = Tree::Fn(LandRoot)?;

	Filter(&mut Targets, Only.as_deref());

	let mut Report = Report {
		Targets,
		Outcomes: Vec::new(),
	};

	match DryRun {
		true => {
			Show::Fn(&Report);

			Ok(())
		}

		false => {
			let Outcomes = Native(&Report.Targets)?;

			External(LandRoot, &Report.Targets)?;

			Report.Outcomes = Outcomes;

			Show::Fn(&Report);

			Ok(())
		}
	}
}

/// Keep only the passes `--only` names, or every pass when it names none.
fn Filter(Targets:&mut Vec<Target>, Only:Option<&[Kind]>) {
	let Some(Only) = Only else {
		return;
	};

	Targets.retain(|Each| Only.contains(&Each.Kind));
}

/// Run the two passes that write in Rust, one file at a time.
fn Native(Targets:&[Target]) -> Result<Vec<Outcome>> {
	let mut Outcomes:Vec<Outcome> = Vec::new();

	for Each in Targets {
		let Done = match Each.Kind {
			Kind::LineEnding => LineEnding::Fn(Each)?,

			Kind::Markdown => Markdown::Fn(Each)?,

			_ => continue,
		};

		Outcomes.push(Done);
	}

	Ok(Outcomes)
}

/// Hand each file to the program that owns its language.
fn External(LandRoot:&Path, Targets:&[Target]) -> Result<()> {
	let Shells = Collect(Targets, Kind::Shell);
	let Scripts = Collect(Targets, Kind::TypeScript);
	let Pythons = Collect(Targets, Kind::Python);
	let Crates = Collect(Targets, Kind::Rust);

	Shell::Fn(LandRoot, &Shells)?;
	TypeScript::Fn(LandRoot, &Scripts)?;
	Python::Fn(LandRoot, &Pythons)?;

	Rust::Fn(LandRoot, &Crates)
}

/// The paths of one pass, in walk order.
fn Collect(Targets:&[Target], Pass:Kind) -> Vec<PathBuf> {
	let mut Out:Vec<PathBuf> = Vec::new();

	for Each in Targets {
		if Each.Kind == Pass {
			Out.push(Each.Path.clone());
		}
	}

	Out
}
