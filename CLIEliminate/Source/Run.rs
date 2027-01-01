//! # CLIEliminate::Run: one inlining pass, start to finish
//!
//! ## Contract
//!
//! - `Fn(Options:&Options::Struct) -> Result::Type<()>`: run `Process::Run::Fn`
//!   over `Options.Path` and `Options.Glob`, print the totals when
//!   `Options.Verbose` or `Options.DryRun` is set, and return `Ok(())`.
//! - `MUST` print one fixed sentence: `<Files>` file(s) scanned, `<Modified>`
//!   modified, `<Inlined>` binding(s) inlined, plus ` [dry-run]` when
//!   `Options.DryRun` is set (mechanism: `println!` with `concat!`).
//! - `MUST NOT` print when both `Verbose` and `DryRun` are false (mechanism:
//!   `match`).
//! - Propagates `Generator::Runtime::Error::Enum::IO` for a read/write failure
//!   and `Generator::Runtime::Error::Enum::Refused` for a transform or pattern
//!   failure.
//!
//! ## Limits
//!
//! - Does not parse a command line; `CLIEliminate` resolves `Options`.
//! - Does not choose a process exit status; the dispatcher decides from the
//!   returned error.
//! - Returns no totals to the caller; the printed line is the only report.

/// Run one inlining pass over the tree the options name.
///
/// Prints the totals when `Options.Verbose` or `Options.DryRun` is set.
///
/// # Errors
///
/// Returns `Generator::Runtime::Error::Enum::IO` for a file failure and
/// `Generator::Runtime::Error::Enum::Refused` for a transform or pattern
/// failure.
pub fn Fn(
	Options: &crate::CLIEliminateCLIEliminate,
) -> ::Generator::Runtime::Error::Result::ErrorResultType<()> {

	let Stats = super::Process::Run::Fn(&Options.Path, &Options.Glob, Options)?;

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
