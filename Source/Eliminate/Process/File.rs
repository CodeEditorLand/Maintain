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
///
/// The answer is what this file contributed, and - on a dry run - the text it
/// would have written. Nothing is printed here: the pass runs on the pool, so
/// the driver owns the order a reader sees.
pub(super) fn Fn(
	FilePath:&Path,

	Options:&crate::Eliminate::Options::Struct,
) -> crate::Eliminate::Result::Type<(
	crate::Eliminate::Stats::Struct,
	Option<String>,
)> {
	let Source = fs::read_to_string(FilePath)?;

	let Transformed = match Options.Reformat {
		true => crate::Eliminate::Transform::Run::Fn(&Source, Options),

		false => crate::Eliminate::Transform::RunPreserve::Fn(&Source, Options),
	}
	.map_err(|Cause| {
		match Cause {
			crate::Eliminate::Error::Enum::Parse { Source, .. } => {
				crate::Eliminate::Error::Enum::Parse {
					Path:FilePath.display().to_string(),

					Source,
				}
			},

			Other => Other,
		}
	})?;

	let Some(Rewritten) = Transformed else {
		return Ok((crate::Eliminate::Stats::Struct::default(), None));
	};

	let Before = Source
		.lines()
		.filter(|Line| Line.trim_start().starts_with("let "))
		.count();

	let After = Rewritten
		.lines()
		.filter(|Line| Line.trim_start().starts_with("let "))
		.count();

	let Removed = Before.saturating_sub(After);

	let Contribution = crate::Eliminate::Stats::Struct {
		// The caller counts the file as processed whether or not it changed;
		// this value is what the transform itself contributed.
		FilesProcessed:0,

		FilesModified:1,

		BindingsInlined:Removed,
	};

	match Options.DryRun {
		true => {
			// The preview is returned, not printed: the pass runs on the pool,
			// so the driver is the only place a block can be written in order.
			return Ok((Contribution, Some(Rewritten)));
		},

		false => {
			fs::write(FilePath, Rewritten)?;
		},
	}

	Ok((Contribution, None))
}
