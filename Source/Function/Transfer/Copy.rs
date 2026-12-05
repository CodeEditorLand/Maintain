//=============================================================================//
// File Path: Element/Maintain/Source/Function/Transfer/Copy.rs
//=============================================================================//
// Module: Copy
//
// Brief Description: Copy one tree into another, and only what differs.
//
// WHY THIS EXISTS:
// ================
//
// A documentation transfer is a copy that is safe to repeat: the second run
// finds every file already equal and writes nothing. That only holds if
// sameness is decided by content, so the plan reads both sides of every
// file, records the answer, and the copy writes the files whose bytes
// actually differ.
//
// The walk is the tree's own ignore rules, because build output and
// installed dependencies are not documentation. A file the source tree
// hides from itself is a file the transfer does not carry.
//
// WHAT IT REFUSES:
// ================
//
// - A deletion: the destination is written, never pruned, so a copy cannot
//   remove work the source does not know about.
// - A timestamp: a file is copied because its bytes differ, not because
//   its date does.
// - A write without `--apply`: the plan is printed and the refusal says
//   what would unlock it.
// - Two contradictory flags: `--dry-run` and `--apply` together is an
//   error, because one of them has to be wrong.
//=============================================================================//

use std::{
	fs, io,
	path::{Path, PathBuf},
};

use ignore::WalkBuilder;

use crate::Interface::{
	Error::{Error, Result},
	Transfer::{File::File, TransferPlan::TransferPlan},
};

/// Print the plan, then copy the files that differ only on request.
pub fn Fn(
	Source:&Path,
	Destination:&Path,
	DryRun:bool,
	Apply:bool,
) -> Result<()> {
	if DryRun && Apply {
		return Err(Error::Refused(
			"--dry-run and --apply contradict each other".to_string(),
		));
	}

	if !Source.is_dir() {
		return Err(Error::Refused(format!(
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
		}

		false => {
			println!("  refuse\twriting requires --apply");

			println!("  note\t{} files differ", Differing(&Plan));

			Ok(())
		}
	}
}

/// Read both trees and record which files differ.
fn Build(Source:&Path, Destination:&Path) -> Result<TransferPlan> {
	let Walk = WalkBuilder::new(Source)
		.hidden(false)
		.follow_links(false)
		.build();

	let mut Files:Vec<File> = Vec::new();

	for Each in Walk {
		let Entry = match Each {
			Ok(Entry) => Entry,

			Err(_) => continue,
		};

		let IsFile = match Entry.file_type() {
			Some(Kind) => Kind.is_file(),

			None => false,
		};

		match IsFile {
			true => {}

			false => continue,
		};

		let At = Entry.path();

		let Relative = match At.strip_prefix(Source) {
			Ok(Each) => Each.to_path_buf(),

			Err(_) => continue,
		};

		let Same = Same(At, &Destination.join(&Relative))?;

		Files.push(File {
			Path: At.to_path_buf(),
			Relative,
			Same,
		});
	}

	Files.sort_by(|Left, Right| Left.Relative.cmp(&Right.Relative));

	Ok(TransferPlan {
		Source: Source.to_path_buf(),
		Destination: Destination.to_path_buf(),
		Files,
	})
}

/// Whether two paths hold the same bytes, with an absent side counting no.
fn Same(Left:&Path, Right:&Path) -> Result<bool> {
	let Source = fs::read(Left).map_err(Error::Io)?;

	let Target = match fs::read(Right) {
		Ok(Each) => Each,

		Err(Cause) => match Cause.kind() {
			io::ErrorKind::NotFound => return Ok(false),

			_ => return Err(Error::Io(Cause)),
		},
	};

	Ok(Source == Target)
}

/// Copy every file whose bytes differ, and report how many moved.
fn Carry(Plan:&TransferPlan) -> Result<usize> {
	let mut Written = 0usize;

	for Each in &Plan.Files {
		if Each.Same {
			continue;
		}

		let At = Plan.Destination.join(&Each.Relative);

		match At.parent() {
			Some(Parent) => {
				fs::create_dir_all(Parent).map_err(Error::Io)?;
			}

			None => {}
		}

		fs::copy(&Each.Path, &At).map_err(Error::Io)?;

		Written += 1;
	}

	Ok(Written)
}

/// How many files the destination does not already hold.
fn Differing(Plan:&TransferPlan) -> usize {
	let mut Count = 0usize;

	for Each in &Plan.Files {
		match Each.Same {
			true => {}

			false => Count += 1,
		}
	}

	Count
}

/// Render one transfer plan as the lines the verb prints.
fn Show(Plan:&TransferPlan) {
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

/// The path a destination file is written to, for a caller that prints it.
fn Target(Plan:&TransferPlan, Each:&File) -> PathBuf {
	Plan.Destination.join(&Each.Relative)
}
