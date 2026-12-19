//! # Eliminate::Process::File: one file, read, transformed, written
//!
//! ## What this is
//!
//! One file's pass: read it, hand it to the inliner, count the bindings that
//! disappeared, format the result with the Land `rustfmt.toml` when
//! `--Reformat` asked for it, and write it back unless this is a dry run.
//!
//! ## Why it exists
//!
//! A parse failure has no path of its own, so the caller stamps the file it
//! was reading onto the error. The transform reports how many bindings it
//! removed, and that count is what the totals sum.
//!
//! The byte-preserving inliner is the engine for both modes: its edits keep
//! the author's comments, which an AST renderer drops. `--Reformat` then
//! hands the inlined text to the repository formatter instead of rendering
//! the AST through `prettyplease`.
//!
//! ## What it refuses
//!
//! - A write on a dry run: the transformed text is logged, not stored.
//! - An unstamped parse error: the file name is always attached.
//! - A changed file that is not counted: a write implies `FilesModified`.
//! - A non-repository style on `--Reformat`: the rendered text is passed
//!   through the Land `rustfmt.toml` before it is previewed or written.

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

	let Script = match FilePath.extension().and_then(|Each| Each.to_str()) {
		Some("ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs") => {
			true
		},

		_ => false,
	};

	let (Transformed, Inlined) = match Script {
		true => {
			crate::Eliminate::TypeScript::Fn(
				&Source,
				&FilePath.display().to_string(),
				Options,
			)?
		},

		false => {
			crate::Eliminate::Transform::Preserve::Counted(&Source, Options)
				.map_err(|Cause| {
					match Cause {
						crate::Eliminate::Error::Enum::Parse {
							Source, ..
						} => {
							crate::Eliminate::Error::Enum::Parse {
								Path:FilePath.display().to_string(),

								Source,
							}
						},

						Other => Other,
					}
				})?
		},
	};

	let Rewritten = M!(Let_Some(Transformed, Rewritten, {
		return Ok((crate::Eliminate::Stats::Struct::default(), None));
	}));

	let Rewritten = match Options.Reformat {
		true => {
			M!(Take_Some_Or(
				crate::Eliminate::Format::Fn(&Rewritten),
				Formatted,
				Rewritten
			))
		},

		false => Rewritten,
	};

	let Contribution = crate::Eliminate::Stats::Struct {
		// The caller counts the file as processed whether or not it changed;
		// this value is what the transform itself contributed.
		FilesProcessed:0,

		FilesModified:1,

		BindingsInlined:Inlined,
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
