//! # Repository::Gitlink::Sync::Init: clone and check out every declared submodule
//!
//! ## Contract
//!
//! - `Fn(LandRoot: &Path, DryRun: bool) -> Type<()>`: walk `LandRoot` up to
//!   depth 8 and initialise every declared submodule whose clone is absent,
//!   reporting per-submodule outcomes.
//! - `MUST NOT` call `update` on an already-initialised submodule (mechanism:
//!   the `Initialised` check increments `Already` and skips the update).
//! - `MUST NOT` clone when `DryRun` is true (mechanism: `match` on `DryRun`).
//! - `MUST NOT` stop on a clone failure; the failure is warned and the walk
//!   continues (mechanism: `match` on `Each.update` returning `Err`).
//! - Refuses a submodule-list read failure as `Enum::Git` (mechanism: `Result`
//!   via `map_err` and `?`).
//!
//! ## Limits
//!
//! - Does not clone a submodule declared in `.gitmodules` but absent from the
//!   index; it reports it as declared-only.
//! - Does not recurse past `Cap` (8) levels of nested submodules.
//! - Does not verify that the remote is reachable before attempting `update`.
//!
//! Implementation detail: `Walk::Fn::Fn`, `Cap::Const` and `Counts::InitCountsRow` are
//! used by `Fn` alone.

pub mod Cap;

pub mod Counts;

pub mod Walk;

/// Clone and check out every declared submodule below the root.
///
/// # Errors
///
/// Returns an error when the repository scope cannot be resolved or when a
/// repository's submodule list cannot be read.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> ErrorResultType<()> {

	Report::Line(
		Word::Submodule,

		&[
			"init",

			"recursive",

			::Runtime::Report::Phase::Fn(DryRun, "dry-run", "apply"),
		],
	);

	let mut Tally =
		Counts::InitCountsRow { Already:0, Cloned:0, Declared:0, Failed:0 };

	Walk::Fn(LandRoot, 0, DryRun, &mut Tally)?;

	Report::Detail(
		Word::Done,

		&[
			&Tally.Cloned.to_string(),

			"cloned",

			&Tally.Already.to_string(),

			"already",

			&Tally.Declared.to_string(),

			"declared-only",

			&Tally.Failed.to_string(),

			"failed",
		],
	);

	Ok(())
}

use std::path::Path;

use Evidential::Record::Word::Enum::RecordWord as Word;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Runtime::Report;
