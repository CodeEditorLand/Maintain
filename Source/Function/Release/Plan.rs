//=============================================================================//
// File Path: Element/Maintain/Source/Function/Release/Plan.rs
//=============================================================================//
// Module: Plan
//
// Brief Description: The `release` verb: print the plan, write on request.
//
// WHY THIS EXISTS:
// ================
//
// A release is the one maintenance verb whose mistake is expensive: a
// version written into eleven manifests cannot be reviewed after the fact.
// So the verb builds the whole plan first, prints it in the terms a reader
// checks - the version, each manifest and the version it holds now, and the
// entries the changelog would carry - and only then, and only with
// `--apply`, runs the same reader again to write.
//
// WHAT IT REFUSES:
// ================
//
// - A write without `--apply`: the plan is printed and the refusal says
//   what would unlock it.
// - Two contradictory flags: `--dry-run` and `--apply` together is an
//   error, because one of them has to be wrong.
// - A count instead of the work: every manifest and every entry is
//   printed, so a summary can never hide one.
// - Its own root: the caller resolves it, so every reader sees the same
//   tree.
//=============================================================================//

use std::path::Path;

use crate::Interface::{
	Error::{Error, Result},
	Release::ReleasePlan,
};

use super::{Bump, Notes};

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
) -> Result<()> {
	if DryRun && Apply {
		return Err(Error::Refused(
			"--dry-run and --apply contradict each other".to_string(),
		));
	}

	let To = match To {
		Some(Each) => Each,

		None => Head,
	};

	let Plan = ReleasePlan {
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

			println!("  written	{}	manifests", Changed);

			Ok(())
		}

		false => {
			println!("  refuse	writing requires --apply");

			println!("  note	{} manifests would change", Changed);

			Ok(())
		}
	}
}

/// Render one release plan as the lines the verb prints.
fn Show(Plan:&ReleasePlan) {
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
