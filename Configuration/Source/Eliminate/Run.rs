//! # Eliminate::Run: one inlining pass, start to finish
//!
//! ## Contract
//!
//! - `Fn(Options:&Options::Struct) -> Result::Type<()>`: run
//!   `Eliminate::Process::Run::Fn` over `Options.Path` and `Options.Glob`,
//!   print the totals when `Options.Verbose` or `Options.DryRun` is set, and
//!   return `Ok(())`.
//! - `MUST` print one fixed sentence: `<Files>` file(s) scanned, `<Modified>`
//!   modified, `<Inlined>` binding(s) inlined, plus ` [dry-run]` when
//!   `Options.DryRun` is set (mechanism: `println!` with `concat!`).
//! - `MUST NOT` print when both `Verbose` and `DryRun` are false (mechanism:
//!   `match`).
//! - Refuses an `Eliminate::Error::Enum::IO` as `Runtime::Error::Enum::IO` and
//!   every other failure as `Runtime::Error::Enum::Refused` carrying its
//!   `to_string()` text (mechanism: `Result`, `map_err`).
//!
//! ## Limits
//!
//! - Does not parse a command line; `CLI::Eliminate` resolves `Options`.
//! - Does not choose a process exit status; the dispatcher decides from the
//!   returned error.
//! - Returns no totals to the caller; the printed line is the only report.

/// Run one inlining pass over the tree the options name.
///
/// Prints the totals when `Options.Verbose` or `Options.DryRun` is set.
///
/// # Errors
///
/// Returns `Runtime::Error::Enum::IO` for an `Eliminate` IO failure and
/// `Runtime::Error::Enum::Refused` for any other `Eliminate` error.
pub fn Fn(
	Options:&crate::Eliminate::Options::Struct,
) -> crate::Runtime::Error::Result::Type<()> {
	let Stats = crate::Eliminate::Process::Run::Fn(
		&Options.Path,
		&Options.Glob,
		Options,
	)
	.map_err(|Cause| {
		match Cause {
			crate::Eliminate::Error::Enum::IO(Inner) => {
				crate::Runtime::Error::Enum::IO(Inner)
			},

			Other => crate::Runtime::Error::Enum::Refused(Other.to_string()),
		}
	})?;

	match Options.Verbose || Options.DryRun {
		true => {
			println!(
				concat!(
					"Eliminate: {} file(s) scanned, {} modified, ",
					"{} binding(s) inlined{}"
				),
				Stats.FilesProcessed,
				Stats.FilesModified,
				Stats.BindingsInlined,
				match Options.DryRun {
					true => " [dry-run]",
					false => "",
				}
			);
		},

		false => {},
	}

	Ok(())
}
