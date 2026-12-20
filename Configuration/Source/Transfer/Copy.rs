//! # Transfer::Copy: copy one tree into another, and only what differs
//!
//! ## Contract
//!
//! - `Fn(<Source>, <Destination>, <DryRun>, <Apply>) -> Type<()>`: walks
//!   `Source` under its own ignore rules, compares both sides of every file,
//!   prints the plan and copies only the files whose bytes differ when `Apply`
//!   is true.
//! - `MUST` copy only when the two files' bytes differ; timestamps and sizes
//!   are never consulted (mechanism: `Same` compares full bytes).
//! - `MUST NOT` delete: the destination is written, never pruned.
//! - Refuses contradictory flags: `DryRun` and `Apply` together returns
//!   `Enum::Refused` (mechanism: `match` and `Result`).
//! - Refuses a missing source directory: `Guard` returns `Enum::Refused`
//!   (mechanism: `M!` guard).
//!
//! ## Limits
//!
//! - Does not delete files that exist only in the destination.
//! - Without `Apply`, prints the plan and a `refuse` line but returns `Ok(())`;
//!   writing is opt-in.
//! - Does not report a source path that cannot be made relative to `Source`; it
//!   is skipped.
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
///
/// # Errors
///
/// Returns `Err` when `DryRun` and `Apply` are both set, when `Source` is not
/// a directory, when the source cannot be read or walked, or when a
/// destination file cannot be read or written.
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

	M!(Guard(
		Source.is_dir(),

		Enum::Refused(format!(
			"source is not a directory: {}",

			Source.display()
		))
	));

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

	let Found = Crawl::Fn(&Request, |_:&Entry| true, |Entry:&Entry| Entry.File);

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
		Destination:Destination.to_path_buf(),
		Files,
		Source:Source.to_path_buf(),
	})
}

/// Whether two paths hold the same bytes, with an absent side counting no.
fn Same(Left:&Path, Right:&Path) -> Type<bool> {

	let Source = fs::read(Left).map_err(Enum::IO)?;

	let Target = M!(Take_Ok(fs::read(Right), Each, Cause, {
		match Cause.kind() {
			io::ErrorKind::NotFound => return Ok(false),

			_ => return Err(Enum::IO(Cause)),
		}
	}));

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
