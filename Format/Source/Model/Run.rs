//! # Format::Model::Run: the `Format` verb, one pass over the whole tree
//!
//! ## Contract
//!
//! - `Fn(&Path, Option<Vec<Kind::FormatKindEnum>>, bool) -> Type<()>`: walk the
//!   tree, filter targets, run the native passes and then the four external
//!   programs, and render the report.
//! - `MUST` filter the finished walk once rather than re-walk for `--Only`
//!   (mechanism: `Tree::Fn` then `Filter::Fn`).
//! - `MUST` run the line-ending pass before every other native pass (mechanism:
//!   `Native::Fn` runs the declared native phase `0` over the whole list first).
//! - `MUST NOT` run a native or external pass or write anything when `DryRun`
//!   is true (mechanism: `match DryRun` returns from the `true` arm after
//!   `Show::Fn`).
//! - Refuses a native or external failure that is not reported: the report is
//!   rendered and the error returned (mechanism: `M!` and `match External`
//!   returning `Err`).
//!
//! ## Limits
//!
//! - Does not resolve `LandRoot`; the caller supplies one root for every pass.
//! - Does not abort on a program's non-zero exit code; each program pass prints
//!   stderr and continues.
//! - Does not record external program work in `Report.Outcomes`; only native
//!   passes produce outcomes.
//! - External programs (`rustfmt`, `prettier`, shell and Python formatters)
//!   write files themselves; before the pass `Integrity::Backup::Take` snapshots
//!   the parser-scanned non-test targets within `Backup::Budget::Const` (64 MiB),
//!   and the post-pass `Scan::Targets` refusal or an external-pass failure
//!   restores those snapshots through `Backup::Restore` (the transient-lock
//!   retry writer). Native rules refuse before writing via `Integrity::Guard`.
//! - Backup limits: snapshot reads happen before the external pass, so a read
//!   failure or total size over the 64 MiB budget disables rollback for the
//!   whole pass (`Take::Fn` returns `None`) instead of restoring a subset;
//!   shell/Python/Markdown targets and files external programs write outside
//!   the walk are not restored. A failed rollback is appended to the refusal.
//!
//! Because: the order is the ported one; a program that reads a file with a
//! carriage return may write it back, so line endings are normalised first,
//! blank lines and Markdown tables follow, and the four programs run last.
//!
//! Implementation detail: `Filter::Fn`, `Native::Fn`, `External::Fn`,
//! `Merge::Fn` and `Collect::Fn` are private helpers of `Fn`; `Merge::Fn` is
//! called by `Native::Fn` alone.

mod Filter;

pub(crate) mod Native;

mod External;

mod Merge;

mod Collect;

/// Format one tree, or print what a run would cover.
///
/// # Errors
///
/// Returns `Err` when the walk or a native or external pass fails.
pub fn Fn(
	LandRoot: &Path,

	Only: Option<Vec<Kind::FormatKindEnum>>,

	DryRun: bool,
) -> ErrorResultType<()> {
	// Refresh the exclusion mirrors before the walk reads `.prettierignore`
	// and the formatter programs read `rustfmt.toml`; on a dry run this only
	// compares and writes nothing.
	let _ = crate::Exclusion::Project::Fn(LandRoot, DryRun)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	let mut Targets = Tree::Fn(LandRoot)?;

	crate::Model::Run::Filter::Fn(&mut Targets, Only.as_deref());

	let mut Report = Report::ModelReportRow { Outcomes: Vec::new(), Targets };

	match DryRun {
		true => {
			Show::Fn(&Report, true);

			Ok(())
		},

		false => {
			crate::Integrity::Scan::Targets::Fn(&Report.Targets)
				.map_err(
					::Generator::Runtime::Error::RuntimeErrorEnum::Refused,
				)?;

			let Outcomes = M!(Take_Ok(
				crate::Model::Run::Native::Fn(&Report.Targets),
				Outcomes,
				Error,
				{
					Show::Fn(&Report, true);

					return Err(Error);
				}
			));

			Report.Outcomes = Outcomes;

			let Backup = crate::Integrity::Backup::Take::Fn(&Report.Targets);

			match crate::Model::Run::External::Fn(LandRoot, &Report.Targets) {
				Ok(()) => {
					if let Err(Why) =
						crate::Integrity::Scan::Targets::Fn(&Report.Targets)
					{
						let mut Refusal = Why;

						if let Some(Entries) = &Backup {
							if let Err(Error) =
								crate::Integrity::Backup::Restore::Fn(Entries)
							{
								Refusal = format!(
									"{Refusal}; rollback failed: {Error}"
								);
							}
						}

						return Err(
							::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
								Refusal,
							),
						);
					}
				},

				Err(Error) => {
					if let Some(Entries) = &Backup {
						let _ =
							crate::Integrity::Backup::Restore::Fn(Entries);
					}

					Show::Fn(&Report, true);

					return Err(Error);
				},
			}

			Show::Fn(&Report, false);

			Ok(())
		},
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{
	Context::Tree,
	Kind,
	Model::{Report, Show},
};
