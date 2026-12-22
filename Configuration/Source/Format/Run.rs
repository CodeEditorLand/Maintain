//! # Format::Run: the `Format` verb, one pass over the whole tree
//!
//! ## Contract
//!
//! - `Fn(&Path, Option<Vec<Kind::Enum>>, bool) -> Type<()>`: walk the tree,
//!   filter targets, run the native passes and then the four external programs,
//!   and render the report.
//! - `MUST` filter the finished walk once rather than re-walk for `--Only`
//!   (mechanism: `Tree::Fn` then `Filter`).
//! - `MUST` run the line-ending pass before every other native pass (mechanism:
//!   `Native` splits `Dos2Unix` targets first).
//! - `MUST NOT` run a native or external pass or write anything when `DryRun`
//!   is true (mechanism: `match DryRun` returns from the `true` arm after
//!   `Show::Fn`).
//! - Refuses a native or external failure that is not reported: the report is
//!   rendered and the error returned (mechanism: `M!` and `match External`
//!   returning `Err`).
//!
//! ## Limits
//!
//! - Does not resolve `LandRoot`; the caller supplies one root for every pass.
//! - Does not abort on a program's non-zero exit code; each program pass prints
//!   stderr and continues.
//! - Does not record external program work in `Report.Outcomes`; only native
//!   passes produce outcomes.
//!
//! Because: the order is the ported one; a program that reads a file with a
//! carriage return may write it back, so line endings are normalised first,
//! blank lines and Markdown tables follow, and the four programs run last.
//!
//! Implementation detail: `Filter`, `Native`, `External`, `Merge` and
//! `Collect` are private helpers of `Fn`; `Merge` is called by `Native`
//! alone.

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
///
/// # Errors
///
/// Returns `Err` when the walk or a native or external pass fails.
pub fn Fn(
	LandRoot:&Path,

	Only:Option<Vec<Kind::Enum>>,

	DryRun:bool,
) -> Type<()> {

	let mut Targets = Tree::Fn(LandRoot)?;

	Filter(&mut Targets, Only.as_deref());

	let mut Report = Report::Struct { Outcomes:Vec::new(), Targets };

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

	Outcomes.extend(
		Pool::Fn(
			&{
				let Eliminated:Vec<usize> = (0..Targets.len())
					.filter(|Index| {
						Targets[*Index].Kind != Kind::Enum::Dos2Unix
					})
					.collect();

				Eliminated
			},

			|Index| {
				let Each = &Targets[*Index];

				match Each.Kind {
					Kind::Enum::Markdown => Ok(Some(Markdown::Fn(Each)?)),

					Kind::Enum::Rust => {
						let Sorted = Keys::Rust(Each)?;

						Ok(Some(Merge(Sorted, Blank::Rust::Fn(Each)?)))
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
			},
		)?
		.into_iter()
		.flatten(),
	);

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
		Changed:A.Changed || B.Changed,

		Kind:B.Kind,

		Path:B.Path.clone(),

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
