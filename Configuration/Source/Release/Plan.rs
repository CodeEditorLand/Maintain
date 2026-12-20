//! # Release::Plan: the `release` verb, print the plan, write on request
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Version, From, To, DryRun, Apply) -> Type<()>`: builds the
//!   release plan (`Bump` with `Apply = false`, `Note` over `From..To` or
//!   `HEAD`), prints it, and writes the new version only when `Apply` is true.
//! - `MUST NOT` write unless `Apply` is true (mechanism: `match Apply`).
//! - Refuses `DryRun` and `Apply` together (mechanism: `Enum::Refused`).
//! - `MUST` print every crate and every note entry, plus totals (mechanism:
//!   `Show`).
//!
//! ## Limits
//!
//! - Does not resolve `LandRoot`; the caller supplies it.
//! - Does not re-verify the written manifests; the `Changed` count comes from
//!   the pre-write read.
//!
//! Because: a version written into many manifests cannot be reviewed after the
//! fact, so the whole plan is printed before anything is written.
//!
//! Implementation detail: `Head` is the revision read when no end is named, and
//! `Show` is used by `Fn` alone.

use std::path::Path;

use crate::{
	Release::{Bump, Note, Struct},
	Runtime::Error::{Enum, Result::Type},
};

/// The revision a release reads when no end is named.
const Head:&str = "HEAD";

/// Print the plan, then write it only when the caller asked for a write.
///
/// # Errors
///
/// Returns `Enum::Refused` when both `DryRun` and `Apply` are set, or an error
/// from `Bump::Fn` or `Note::Fn`.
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

	let To = M!(Take_Some_Or(To, Each, Head));

	let Plan = Struct {
		Crates:Bump::Fn(LandRoot, Version, false)?,

		Notes:Note::Fn(LandRoot, From, To)?,

		Version:Version.to_string(),
	};

	Show(&Plan);

	let Changed =
		Plan.Crates.iter().filter(|Each| Each.Version != Plan.Version).count();

	match Apply {
		true => {
			Bump::Fn(LandRoot, Version, true)?;

			println!("  written\t{}\tmanifests", Changed);

			Ok(())
		},

		false => {
			println!("  refuse\twriting requires --apply");

			println!("  note\t{} manifests would change", Changed);

			Ok(())
		},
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
