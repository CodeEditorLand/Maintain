
//! # Update::Apply: carry out a plan, in order, once
//!
//! ## What this is
//!
//! The applier: every command of a plan, then every write, then the report
//! of what happened.
//!
//! ## Why it exists
//!
//! Commands run before writes, because a tool that resolves versions has to
//! finish before Land pins what it resolved. A failing command stops the
//! run: a half-applied update is worse than a refused one, and the caller
//! still gets the report instead of an abandoned tree. Writes are per file
//! and re-read immediately before editing, so two entries in one manifest
//! never fight over a copy captured while planning.
//!
//! Every command goes through `Runtime::Command`, which is the only place in
//! this crate that starts a process. That is what makes the run auditable:
//! one seam, one place to look, one place to change.
//!
//! ## What it refuses
//!
//! - A second order: the plan's order is the run's order, so a printed plan
//!   and an applied plan cannot disagree.
//! - A stale copy: each write re-reads its file, so a command that changed
//!   the manifest is seen rather than overwritten.
//! - A silent skip: a write that could not land is named with its reason.
//! - A blind write: a file whose text did not change is never touched.
//!
//! Implementation detail: `Run`, `Write`, `Tail` and `Report` are used by
//! `Fn` alone, and each names one step of the sequence.

use std::path::Path;

use crate::Manifest::{Cargo, Kind, NPM};
use crate::Runtime::Command::Output;
use crate::Runtime::Error::Result::Type;
use crate::Update::Plan::{Action, Outcome, Struct};

/// Run every command of a plan, then every write.
pub fn Fn(Plan:&Struct) -> Type<Outcome::Struct> {
	let mut Out = Outcome::Struct {
		Ran: Vec::new(),
		Written: Vec::new(),
		Skipped: Vec::new(),
		Failed: None,
	};

	for Each in &Plan.Actions {
		match Each {
			Action::Enum::Command {
				Label,
				Program,
				Args,
				Cwd,
				..
			} => {
				if !Run(Label, Program, Args, Cwd, &mut Out)? {
					Report(&Out);

					return Ok(Out);
				}
			}

			Action::Enum::Write { .. } => {}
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
			} => Write(
				Ecosystem,
				File,
				Section,
				Name,
				To,
				*Exact,
				&mut Out,
			)?,

			Action::Enum::Command { .. } => {}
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
	let Borrowed:Vec<&str> =
		Args.iter().map(|Each| Each.as_str()).collect();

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
			let mut Manifest = match Cargo::Fn(File) {
				Ok(Manifest) => Manifest,

				Err(_) => {
					Out.Skipped.push(format!(
						"{}: not readable as a Cargo manifest",
						File.display()
					));

					return Ok(());
				}
			};

			let Entry = match Manifest.Entries.iter().find(|Entry| {
				Entry.Name.as_str() == Name
					&& Entry.Section.as_str() == Section
			}) {
				Some(Entry) => Entry.clone(),

				None => {
					Out.Skipped.push(format!(
						"{}: entry vanished from {}",
						Name,
						File.display()
					));

					return Ok(());
				}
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
		}

		Kind::Enum::NPM => {
			let mut Package = match NPM::Fn(File)? {
				Some(Package) => Package,

				None => {
					Out.Skipped.push(format!(
						"{}: not parseable as JSON",
						File.display()
					));

					return Ok(());
				}
			};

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
		}

		Kind::Enum::Python => {
			Out.Skipped.push(format!(
				"{}: python has no version writer - report only",
				File.display()
			));

			Ok(())
		}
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
