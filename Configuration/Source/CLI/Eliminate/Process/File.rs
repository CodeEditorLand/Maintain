//! # CLI::Eliminate::Process::File: one file, read, transformed, written
//!
//! ## Contract
//!
//! - `Fn(FilePath:&Path, Options:&CLI::Eliminate::Struct) ->
//!   Result::Type<(Stats::Struct, Option<String>)>`: read the file, run the
//!   byte-preserving inliner (`TypeScript::Checked` with `Validate` for a
//!   script extension, `Transform::Preserve::Counted` otherwise), format the
//!   result when `Options.Reformat` is true, and write it back unless
//!   `Options.DryRun` is true; the answer is this file's contribution and, on a
//!   dry run, the preview text.
//! - `MUST` stamp the file path onto a parse error (mechanism: `map_err`).
//! - `MUST NOT` print anything (mechanism: no output in this file; `Run`
//!   prints).
//! - `MUST NOT` write on a dry run (mechanism: `match Options.DryRun`).
//! - Refuses an unreadable file, a parse failure and a write failure
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Counts `FilesModified: 1` and `FilesProcessed: 0`; `Run` owns the
//!   processed count.
//! - Returns an empty contribution and `None` when the transform made no
//!   change.
//! - A missing formatter or failed format leaves the inlined text in place
//!   (mechanism: `Take_Some_Or`).
//!
//! Because: the byte-preserving inliner keeps the author's comments, which an
//! AST renderer drops, and the caller owns the printed order.

use std::{fs, path::Path};

/// Error codes and their counts for one script text through Maintain's
/// `TypeCheck`, or `None` when the checker cannot run.
fn Validate(
	Text:&str,

	Path:&std::path::Path,
) -> Option<std::collections::BTreeMap<String, usize>> {
	match crate::TypeCheck::Text(Text, Path, false, true) {
		Ok(Report) => {
			let mut Counts = std::collections::BTreeMap::new();

			for Each in &Report.Diagnostics {
				match Each.Severity.as_str() {
					"error" => {
						*Counts.entry(Each.Code.clone()).or_insert(0usize) += 1;
					},

					_ => {},
				}
			}

			Some(Counts)
		},

		Err(_) => None,
	}
}

/// Map a library failure into the CLI's runtime error.
fn Refused(Cause:Eliminate::Error::Enum) -> crate::Runtime::Error::Enum {
	crate::Runtime::Error::Enum::Refused(Cause.to_string())
}

/// Transform one file and write it back unless the pass is a dry run.
///
/// The answer is what this file contributed, and - on a dry run - the text it
/// would have written. Nothing is printed here: the pass runs on the pool, so
/// the driver owns the order a reader sees.
///
/// # Errors
///
/// Returns `Err` when the file cannot be read, the inliner fails (a parse
/// failure is stamped with `FilePath`), or the write fails.
pub(super) fn Fn(
	FilePath:&Path,

	Options:&crate::CLI::Eliminate::Struct,
) -> crate::Runtime::Error::Result::Type<(
	crate::CLI::Eliminate::Stats::Struct,
	Option<String>,
)> {
	let Rules = Eliminate::Options::Struct {
		InlineComments:Options.InlineComments,

		MaxSize:Options.MaxSize,
	};
	let Source = fs::read_to_string(FilePath)?;

	let Script = matches!(
		Eliminate::Language::Of(FilePath),
		Some(
			Eliminate::Language::Enum::TS
				| Eliminate::Language::Enum::TSX
				| Eliminate::Language::Enum::JS
				| Eliminate::Language::Enum::JSX
		)
	);

	let (Transformed, Inlined) = match Script {
		true => {
			Eliminate::TypeScript::Checked(
				&Source,
				&FilePath.display().to_string(),
				&Rules,
				Validate,
			)
			.map_err(Refused)?
		},

		false => {
			Eliminate::Transform::Preserve::Counted(&Source, &Rules)
				.map_err(|Cause| {
					match Cause {
						Eliminate::Error::Enum::Parse { Source, .. } => {
							Eliminate::Error::Enum::Parse {
								Path:FilePath.display().to_string(),

								Source,
							}
						},

						Other => Other,
					}
				})
				.map_err(Refused)?
		},
	};

	let Rewritten = M!(Let_Some(Transformed, Rewritten, {
		return Ok((crate::CLI::Eliminate::Stats::Struct::default(), None));
	}));

	let Rewritten = match Options.Reformat {
		true => {
			M!(Take_Some_Or(
				crate::CLI::Eliminate::Format::Fn(&Rewritten),
				Formatted,
				Rewritten
			))
		},

		false => Rewritten,
	};

	let Contribution = crate::CLI::Eliminate::Stats::Struct {
		// The caller counts the file as processed whether or not it changed;
		// this value is what the transform itself contributed.
		BindingsInlined:Inlined,

		FilesModified:1,

		FilesProcessed:0,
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
