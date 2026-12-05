//! # Release::Plan: the `release` verb, print the plan, write on request
//!
//! ## What this is
//!
//! The verb: build the whole release plan, print it in the terms a reader
//! checks, and write it only when `--apply` was passed.
//!
//! ## Why it exists
//!
//! A release is the one maintenance verb whose mistake is expensive: a
//! version written into eleven manifests cannot be reviewed after the fact.
//! So the verb builds the whole plan first, prints it in the terms a reader
//! checks - the version, each manifest and the version it holds now, and the
//! entries the changelog would carry - and only then, and only with
//! `--apply`, runs the same reader again to write.
//!
//! ## What it refuses
//!
//! - A write without `--apply`: the plan is printed and the refusal says
//!   what would unlock it.
//! - Two contradictory flags: `--dry-run` and `--apply` together is an
//!   error, because one of them has to be wrong.
//! - A count instead of the work: every manifest and every entry is
//!   printed, so a summary can never hide one.
//! - Its own root: the caller resolves it, so every reader sees the same
//!   tree.
//!
//! Implementation detail: `Head` is the revision read when no end is named,
//! and `Show` is used by `Fn` alone.

use std::path::Path;

use crate::Release::{Bump, Notes, Struct};
use crate::Runtime::Error::{Enum, Result::Type};

/// The revision a release reads when no end is named.
const Head:&str = "HEAD";

/// Print the plan, then write it only when the caller asked for a write.
pub fn Fn(
	LandRoot:&Path,
	Version:&str,
	From:Option<&str>,
	To:Option<&str>,
	DryRun:bool,
	Apply:bool,
) -> Type<()> {
	if DryRun && Apply {
		return Err(Enum::Refused(
			"--dry-run and --apply contradict each other".to_string(),
		));
	}

	let To = match To {
		Some(Each) => Each,

		None => Head,
	};

	let Plan = Struct {
		Version: Version.to_string(),
		Crates: Bump::Fn(LandRoot, Version, false)?,
		Notes: Notes::Fn(LandRoot, From, To)?,
	};

	Show(&Plan);

	let Changed = Plan
		.Crates
		.iter()
		.filter(|Each| Each.Version != Plan.Version)
		.count();

	match Apply {
		true => {
			Bump::Fn(LandRoot, Version, true)?;

			println!("  written\t{}\tmanifests", Changed);

			Ok(())
		}

		false => {
			println!("  refuse\twriting requires --apply");

			println!("  note\t{} manifests would change", Changed);

			Ok(())
		}
	}
}

/// Render one release plan as the lines the verb prints.
fn Show(Plan:&Struct) {
	println!("release\t{}", Plan.Version);

	for Each in &Plan.Crates {
		println!(
			"  crate\t{}\t{}\t{} -> {}",
			Each.Name,
			Each.Path.display(),
			Each.Version,
			Plan.Version
		);
	}

	for Each in &Plan.Notes {
		println!("  entry\t{}", Each);
	}

	println!(
		"total\t{}\tmanifests\t{}\tentries",
		Plan.Crates.len(),
		Plan.Notes.len()
	);
}
