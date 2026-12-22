//! # Update::Apply: carry out a plan, in order, once
//!
//! ## Contract
//!
//! - `Fn(<Plan>) -> Type<Outcome::Struct>`: runs every `Command` action in plan
//!   order, stops at the first failing command, then applies every `Write`
//!   action and prints the report.
//! - `MUST` keep the plan's order: all commands first, then all writes
//!   (mechanism: two sequential loops over `Plan.Actions`).
//! - `MUST` re-read each manifest before editing it, never trusting a
//!   planning-time copy (mechanism: `Write` calls `Cargo::Fn`/`NPM::Fn` per
//!   action).
//! - `MUST` route every program through `Runtime::Command::Run::Fn` (mechanism:
//!   single call site in `Run`).
//! - Refuses a command failure: sets `Outcome.Failed` to its label, prints its
//!   last lines and returns the partial outcome (mechanism: `match` on
//!   `Done.Code`).
//! - Refuses a write that cannot land: records it in `Outcome.Skipped` with the
//!   reason (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not undo writes already applied when a command fails; the partial
//!   outcome is returned.
//! - Does not write Python manifests; a Python write is recorded as skipped
//!   ("report only").
//! - Does not fail the verb on a non-zero command exit; `Fn` returns
//!   `Ok(Outcome)` with `Failed` set.
//!
//! Implementation detail: `Run`, `Write`, `Tail` and `Report` are used by
//! `Fn` alone, and each names one step of the sequence.

use std::path::Path;

use crate::{
	Manifest::{Cargo, Kind, NPM},
	Runtime::{Command::Output, Error::Result::Type},
	Update::Plan::{Action, Outcome, Struct},
};

/// Run every command of a plan, then every write.
///
/// # Errors
///
/// Returns `Err` when a command cannot be started or a manifest writer or
/// parser fails through `?`.
pub fn Fn(Plan:&Struct) -> Type<Outcome::Struct> {

	let mut Out = Outcome::Struct {
		Failed:None,

		Ran:Vec::new(),

		Skipped:Vec::new(),

		Written:Vec::new(),
	};

	for Each in &Plan.Actions {
		match Each {
			Action::Enum::Command { Label, Program, Args, Cwd, .. } => {
				if !Run(Label, Program, Args, Cwd, &mut Out)? {
					Report(&Out);

					return Ok(Out);
				}
			},

			Action::Enum::Write { .. } => {},
		}
	}

	for Each in &Plan.Actions {
		match Each {
			Action::Enum::Write {
				Ecosystem,

				File,

				Section,

				Name,

				To,

				Exact,
				..
			} => Write(Ecosystem, File, Section, Name, To, *Exact, &mut Out)?,

			Action::Enum::Command { .. } => {},
		}
	}

	Report(&Out);

	Ok(Out)
}

/// Run one command and record what it did, or that it stopped the run.
fn Run(
	Label:&str,

	Program:&str,

	Args:&[String],

	Cwd:&Path,

	Out:&mut Outcome::Struct,
) -> Type<bool> {

	let Borrowed:Vec<&str> = Args.iter().map(|Each| Each.as_str()).collect();

	let Done = crate::Runtime::Command::Run::Fn(Program, &Borrowed, Cwd)?;

	if Done.Code == 0 {
		println!("  $ {}", Label);

		Out.Ran.push(Label.to_string());

		return Ok(true);
	}

	println!("  ! {} exited {}", Label, Done.Code);

	Tail(&Done);

	Out.Failed = Some(Label.to_string());

	Ok(false)
}

/// Apply one write, or record why it could not land.
fn Write(
	Ecosystem:&Kind::Enum,

	File:&Path,

	Section:&str,

	Name:&str,

	To:&str,

	Exact:bool,

	Out:&mut Outcome::Struct,
) -> Type<()> {

	match Ecosystem {
		Kind::Enum::Cargo => {
			let mut Manifest = M!(Take_Ok(Cargo::Fn(File), Manifest, _, {
				Out.Skipped.push(format!(
					"{}: not readable as a Cargo manifest",

					File.display()
				));

				return Ok(());
			}));

			let Entry = match Manifest.Entries.iter().find(|Entry| {
				Entry.Name.as_str() == Name && Entry.Section.as_str() == Section
			}) {
				Some(Entry) => Entry.clone(),

				None => {
					Out.Skipped.push(format!(
						"{}: entry vanished from {}",

						Name,

						File.display()
					));

					return Ok(());
				},
			};

			let Original = Cargo::Text::Fn(&Manifest);

			if !Cargo::SetVersion::Fn(&mut Manifest, &Entry, To, Exact) {
				Out.Skipped.push(format!(
					"{}: {} entry cannot be edited safely",

					Name,

					File.display()
				));

				return Ok(());
			}

			if Cargo::Write::Fn(&Manifest, &Original)? {
				Out.Written.push(format!(
					"{}: {} -> {}",

					File.display(),

					Name,

					To
				));
			}

			Ok(())
		},

		Kind::Enum::NPM => {
			let mut Package = M!(Take_Some_Or(NPM::Fn(File)?, Package, {
				Out.Skipped
					.push(format!("{}: not parseable as JSON", File.display()));

				return Ok(());
			}));

			if !NPM::SetVersion::Fn(&mut Package, Section, Name, To) {
				Out.Skipped.push(format!(
					"{}: not present in {}",

					Name,

					File.display()
				));

				return Ok(());
			}

			if NPM::Write::Fn(&Package)? {
				Out.Written.push(format!(
					"{}: {} -> {}",

					File.display(),

					Name,

					To
				));
			}

			Ok(())
		},

		Kind::Enum::Python => {
			Out.Skipped.push(format!(
				"{}: python has no version writer - report only",

				File.display()
			));

			Ok(())
		},
	}
}

/// Print the last lines a failing program wrote.
fn Tail(Done:&Output::Struct) {

	let Lines:Vec<&str> =
		Done.Stdout.lines().chain(Done.Stderr.lines()).collect();

	let Skip = Lines.len().saturating_sub(20);

	for Each in &Lines[Skip..] {
		println!("{}", Each);
	}
}

/// Print what the run did, and what it could not.
fn Report(Out:&Outcome::Struct) {

	let Failed = match &Out.Failed {
		Some(Label) => Label.as_str(),

		None => "none",
	};

	println!(
		"ran {}\twritten {}\tskipped {}\tfailed {}",

		Out.Ran.len(),

		Out.Written.len(),

		Out.Skipped.len(),

		Failed
	);

	for Each in &Out.Skipped {
		println!("  skipped\t{}", Each);
	}
}
