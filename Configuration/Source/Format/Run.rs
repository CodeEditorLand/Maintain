//! # Format::Run: the `Format` verb, one pass over the whole tree
//!
//! ## What this is
//!
//! The dispatcher: the walk, the `--Only` filter, the native passes, the
//! four programs, and the renderer, in the order they run.
//!
//! ## Why it exists
//!
//! The pass is five questions asked of the same list: which files are
//! there, which pass owns each one, what the rules written in Rust do to
//! them, what the four programs do to them, and what the run reports.
//! Putting the order in one place means `--DryRun` and `--Only` are
//! honoured once for every pass instead of being re-implemented per pass,
//! and it means a new formatter is one module and one table row rather than
//! a second entry point.
//!
//! The order is the ported one, and it is not arbitrary. The line ending is
//! normalised first, because a program that reads a file with a carriage
//! return may write it back. The blank-line pass follows, because a
//! boundary it inserts is one the program then folds into its own layout.
//! Markdown tables follow, before Prettier sees a Markdown file's prose.
//! The four programs run last, each over the files it owns, so no program
//! is handed a language it does not own.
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
		Blank,
		Keys,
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
	Runtime::{Error::Result::Type, Pool},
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
			Show::Fn(&Report, true);

			Ok(())
		},

		false => {
			let Outcomes =
				M!(Take_Ok(Native(&Report.Targets), Outcomes, Error, {
					Show::Fn(&Report, true);

					return Err(Error);
				}));

			Report.Outcomes = Outcomes;

			match External(LandRoot, &Report.Targets) {
				Ok(()) => {},

				Err(Error) => {
					Show::Fn(&Report, true);

					return Err(Error);
				},
			}

			Show::Fn(&Report, false);

			Ok(())
		},
	}
}

/// Keep only the passes `--Only` names, or every pass when it names none.
fn Filter(Targets:&mut Vec<Target::Struct>, Only:Option<&[Kind::Enum]>) {
	let Only = M!(Let_Some(Only, Only, {
		return;
	}));

	Targets.retain(|Each| Only.contains(&Each.Kind));
}

/// Run every pass that writes in Rust, one file at a time.
///
/// The line endings go first over the whole list, so a pass that inserts a
/// line never has to think about a carriage return the normaliser has not
/// seen yet. Both loops go through `Runtime::Pool`, so the work is spread
/// over the machine and the outcomes still arrive in walk order.
fn Native(Targets:&[Target::Struct]) -> Type<Vec<Outcome::Struct>> {
	let Ends:Vec<usize> = (0..Targets.len())
		.filter(|Index| Targets[*Index].Kind == Kind::Enum::Dos2Unix)
		.collect();

	let mut Outcomes =
		Pool::Fn(&Ends, |Index| LineEnding::Fn(&Targets[*Index]))?;

	let Language:Vec<usize> = (0..Targets.len())
		.filter(|Index| Targets[*Index].Kind != Kind::Enum::Dos2Unix)
		.collect();

	let Done = Pool::Fn(&Language, |Index| {
		let Each = &Targets[*Index];

		match Each.Kind {
			Kind::Enum::Markdown => Ok(Some(Markdown::Fn(Each)?)),

			Kind::Enum::Rust => {
				let Sorted = Keys::Rust(Each)?;

				let Blanked = Blank::Rust::Fn(Each)?;

				Ok(Some(Merge(Sorted, Blanked)))
			},

			Kind::Enum::Prettier => {
				let Blanked = Blank::TypeScript::Fn(Each)?;

				match Keys::Is_Script(&Each.Path) {
					true => {
						let Sorted = Keys::TypeScript(Each)?;

						Ok(Some(match Blanked {
							Some(Blanked) => Merge(Sorted, Blanked),

							None => Sorted,
						}))
					},

					false => Ok(Blanked),
				}
			},

			_ => Ok(None),
		}
	})?;

	Outcomes.extend(Done.into_iter().flatten());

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

/// Combine two outcomes of the same file: changed if either changed.
fn Merge(A:Outcome::Struct, B:Outcome::Struct) -> Outcome::Struct {
	Outcome::Struct {
		Path:B.Path.clone(),

		Kind:B.Kind,

		Changed:A.Changed || B.Changed,

		Skipped:A.Skipped && B.Skipped,
	}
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
