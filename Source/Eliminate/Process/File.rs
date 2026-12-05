//! # Eliminate::Process::File: one file, read, transformed, written
//!
//! ## What this is
//!
//! One file's pass: read it, hand it to the transform path the options
//! select, count the bindings that disappeared, and write the result back
//! unless this is a dry run.
//!
//! ## Why it exists
//!
//! A parse failure has no path of its own, so the caller stamps the file it
//! was reading onto the error. Counting `let` lines before and after is the
//! only measurement the transform leaves behind, and it is what the totals
//! report.
//!
//! ## What it refuses
//!
//! - A write on a dry run: the transformed text is logged, not stored.
//! - An unstamped parse error: the file name is always attached.
//! - A changed file that is not counted: a write implies `FilesModified`.

use std::{fs, path::Path};

/// Transform one file and write it back unless the pass is a dry run.
pub(super) fn Fn(
	FilePath:&Path,

	Options:&crate::Eliminate::Options::Struct,

	Totals:&mut crate::Eliminate::Stats::Struct,
) -> crate::Eliminate::Result::Type<()> {
	let Source = fs::read_to_string(FilePath)?;

	let Transformed = match Options.Reformat {
		true => crate::Eliminate::Transform::Run::Fn(&Source, Options),

		false => crate::Eliminate::Transform::RunPreserve::Fn(&Source, Options),
	}
	.map_err(|Cause| {
		match Cause {
			crate::Eliminate::Error::Enum::Parse { Source: Src, .. } => {
				crate::Eliminate::Error::Enum::Parse {
					Path:FilePath.display().to_string(),

					Source:Src,
				}
			},

			Other => Other,
		}
	})?;

	let Some(Rewritten) = Transformed else {
		return Ok(());
	};

	Totals.FilesModified += 1;

	let Before = Source
		.lines()
		.filter(|Line| Line.trim_start().starts_with("let "))
		.count();

	let After = Rewritten
		.lines()
		.filter(|Line| Line.trim_start().starts_with("let "))
		.count();

	let Removed = Before.saturating_sub(After);

	Totals.BindingsInlined += Removed;

	match Options.Verbose {
		true => {
			log::info!(
				"{}: {} binding(s) inlined",
				FilePath.display(),
				Removed
			);
		},

		false => {},
	}

	match Options.DryRun {
		true => {
			log::info!(
				"--- {} (dry-run, not written) ---\n{}",
				FilePath.display(),
				Rewritten
			);
		},

		false => {
			fs::write(FilePath, Rewritten)?;
		},
	}

	Ok(())
}
