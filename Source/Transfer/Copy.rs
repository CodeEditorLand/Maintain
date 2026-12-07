//! # Transfer::Copy: copy one tree into another, and only what differs
//!
//! ## What this is
//!
//! The verb: walk the source under its own ignore rules, compare both sides
//! of every file, print the plan, and copy the files whose bytes actually
//! differ - only on request.
//!
//! ## Why it exists
//!
//! A documentation transfer is a copy that is safe to repeat: the second run
//! finds every file already equal and writes nothing. That only holds if
//! sameness is decided by content, so the plan reads both sides of every
//! file, records the answer, and the copy writes the files whose bytes
//! actually differ.
//!
//! The walk is the tree's own ignore rules, because build output and
//! installed dependencies are not documentation. A file the source tree
//! hides from itself is a file the transfer does not carry. The engine is
//! `prun`'s ignore mode, so the transfer reads a tree exactly as the format
//! pass does.
//!
//! ## What it refuses
//!
//! - A deletion: the destination is written, never pruned, so a copy cannot
//!   remove work the source does not know about.
//! - A timestamp: a file is copied because its bytes differ, not because its
//!   date does.
//! - A write without `--apply`: the plan is printed and the refusal says what
//!   would unlock it.
//! - Two contradictory flags: `--dry-run` and `--apply` together is an error,
//!   because one of them has to be wrong.
//!
//! Implementation detail: `Build`, `Same`, `Carry`, `Differing` and `Show`
//! are the five steps of that one operation.

use std::{fs, io, path::Path};

use prun::Crawl::{
	self,
	Entry::Struct as Entry,
	Request::{Respect, Struct as Request},
};

use crate::{
	Runtime::{
		Error::{Enum, Result::Type},
		Pool,
	},
	Transfer::{File, Struct},
};

/// Print the plan, then copy the files that differ only on request.
pub fn Fn(
	Source:&Path,

	Destination:&Path,

	DryRun:bool,

	Apply:bool,
) -> Type<()> {
	if DryRun && Apply {
		return Err(Enum::Refused(
			"--dry-run and --apply contradict each other".to_string(),
		));
	}

	if !Source.is_dir() {
		return Err(Enum::Refused(format!(
			"source is not a directory: {}",
			Source.display()
		)));
	}

	let Plan = Build(Source, Destination)?;

	Show(&Plan);

	match Apply {
		true => {
			let Written = Carry(&Plan)?;

			println!("  written\t{}", Written);

			Ok(())
		},

		false => {
			println!("  refuse\twriting requires --apply");

			println!("  note\t{} files differ", Differing(&Plan));

			Ok(())
		},
	}
}

/// Read both trees and record which files differ.
fn Build(Source:&Path, Destination:&Path) -> Type<Struct> {
	let mut Request = Request::Fn(Source.to_path_buf());

	// The transfer carries what the source tree shows of itself, so the walk
	// reads the source's own ignore rules.
	Request.Respect = Respect::Ignore;

	let Found =
		Crawl::Fn(&Request, |_:&Entry| true, |Entry:&Entry| Entry.File);

	let mut Paths:Vec<(std::path::PathBuf, std::path::PathBuf)> =
		Vec::with_capacity(Found.Paths.len());

	for At in Found.Paths {
		let Relative = match At.strip_prefix(Source) {
			Ok(Each) => Each.to_path_buf(),

			Err(_) => continue,
		};

		Paths.push((At, Relative));
	}

	let Equal = Pool::Fn(&Paths, |(At, Relative)| {
		Same(At, &Destination.join(Relative))
	})?;

	let mut Files:Vec<File::Struct> = Vec::with_capacity(Paths.len());

	for ((At, Relative), Same) in Paths.into_iter().zip(Equal) {
		Files.push(File::Struct { Path:At, Relative, Same });
	}

	Files.sort_by(|Left, Right| Left.Relative.cmp(&Right.Relative));

	Ok(Struct {
		Source:Source.to_path_buf(),
		Destination:Destination.to_path_buf(),
		Files,
	})
}

/// Whether two paths hold the same bytes, with an absent side counting no.
fn Same(Left:&Path, Right:&Path) -> Type<bool> {
	let Source = fs::read(Left).map_err(Enum::IO)?;

	let Target = match fs::read(Right) {
		Ok(Each) => Each,

		Err(Cause) => {
			match Cause.kind() {
				io::ErrorKind::NotFound => return Ok(false),

				_ => return Err(Enum::IO(Cause)),
			}
		},
	};

	Ok(Source == Target)
}

/// Copy every file whose bytes differ, and report how many moved.
fn Carry(Plan:&Struct) -> Type<usize> {
	let Differing:Vec<usize> = (0..Plan.Files.len())
		.filter(|Index| !Plan.Files[*Index].Same)
		.collect();

	let Done = Pool::Fn(&Differing, |Index| -> Type<usize> {
		let Each = &Plan.Files[*Index];

		let At = Plan.Destination.join(&Each.Relative);

		match At.parent() {
			Some(Parent) => {
				fs::create_dir_all(Parent).map_err(Enum::IO)?;
			},

			None => {},
		}

		fs::copy(&Each.Path, &At).map_err(Enum::IO)?;

		Ok(1)
	})?;

	Ok(Done.iter().sum())
}

/// How many files the destination does not already hold.
fn Differing(Plan:&Struct) -> usize {
	let mut Count = 0usize;

	for Each in &Plan.Files {
		match Each.Same {
			true => {},

			false => Count += 1,
		}
	}

	Count
}

/// Render one transfer plan as the lines the verb prints.
fn Show(Plan:&Struct) {
	println!(
		"transfer\t{}\t{}",
		Plan.Source.display(),
		Plan.Destination.display()
	);

	for Each in &Plan.Files {
		let Word = match Each.Same {
			true => "same",

			false => "copy",
		};

		println!("  {}\t{}", Word, Each.Relative.display());
	}

	println!("total\t{}", Plan.Files.len());
}
