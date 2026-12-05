
//! # Eliminate::Run: one inlining pass, start to finish
//!
//! ## What this is
//!
//! The verb: initialise the logger, walk the tree the options name, rewrite
//! every file that has a single-use binding, and print the totals when the
//! caller asked to see them.
//!
//! ## Why it exists
//!
//! The parser states the options and this function spends them, so the
//! transform itself never reads a command line. The totals are printed here
//! because this is the only frame that holds the whole run.
//!
//! ## What it refuses
//!
//! - A second parse: the options are resolved by `CLI::Eliminate`.
//! - A process exit: the dispatcher decides the status from the returned
//!   error, so a caller can inline a file without losing the process.
//! - A renamed total line: the printed sentence is the contract.

/// Run one inlining pass over the tree the options name.
pub fn Fn(
	Options:&crate::Eliminate::Options::Struct,
) -> crate::Runtime::Error::Result::Type<()> {
	crate::Eliminate::Log::Fn();

	let Stats =
		crate::Eliminate::Process::Run::Fn(&Options.Path, &Options.Glob, Options)
			.map_err(|Cause| match Cause {
				crate::Eliminate::Error::Enum::IO(Inner) => {
					crate::Runtime::Error::Enum::IO(Inner)
				}

				Other => {
					crate::Runtime::Error::Enum::Refused(Other.to_string())
				},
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
		}

		false => {}
	}

	Ok(())
}
