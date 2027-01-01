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
//! Implementation detail: `Head::Const` is the revision read when no end is
//! named, and `Show::Fn` is used by `Fn` alone.

pub mod Head;

pub mod Show;

/// Print the plan, then write it only when the caller asked for a write.
///
/// # Errors
///
/// Returns `Enum::Refused` when both `DryRun` and `Apply` are set, or an error
/// from `Bump::Fn` or `Note::Fn`.
pub fn Fn(
	LandRoot: &Path,

	Version: &str,

	From: Option<&str>,

	To: Option<&str>,

	DryRun: bool,

	Apply: bool,
) -> ErrorResultType<()> {

	if DryRun && Apply {
		return Err(RuntimeErrorEnum::Refused(
			"--dry-run and --apply contradict each other".to_string(),
		));
	}

	let To = M!(Take_Some_Or(To, Each, Head::Const));

	let Plan = ReleaseRelease {
		Crates: Bump::Fn(LandRoot, Version, false)?,

		Notes: Note::Fn(LandRoot, From, To)?,

		Version: Version.to_string(),
	};

	Show::Fn(&Plan);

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

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::{Bump, Note, ReleaseRelease};
