//! # CLIEliminate::Process::File::Fn: one file, read, transformed, written
//!
//! ## Contract
//!
//! - `Fn(FilePath:&Path, Options:&CLIEliminate::CLIEliminateCLIEliminate) ->
//!   Result::Type<(Stats::CLIEliminateStatsRow, Option<String>)>`: read the file, run the
//!   byte-preserving inliner (`Stage::TypeScript::Checked::Fn` with
//!   `Generator::TypeCheck::Counts` for a script extension,
//!   `Transform::Apply::Preserve::Counted::Fn` otherwise), format the result
//!   when `Options.Reformat` is true, and write it back unless `Options.DryRun`
//!   is true; the answer is this file's contribution and, on a dry run, the
//!   preview text.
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
pub(in crate::Process) fn Fn(
	FilePath:&Path,

	Options:&crate::CLIEliminateCLIEliminate,
) -> ::Generator::Runtime::Error::Result::ErrorResultType<(
	crate::Stats::CLIEliminateStatsRow,

	Option<String>,
)> {

	let mut Rules = Eliminate::Contract::Options::New::Of(Options.MaxSize);

	Rules.Body.InlineComments = Options.InlineComments;

	let Source = Hosted::Scan::File::Text(FilePath)?;

	let (Transformed, Inlined) = match matches!(
		Eliminate::Contract::Language::Of::Fn(FilePath),

		Some(
			Eliminate::Contract::Language::ContractLanguage::TS
				| Eliminate::Contract::Language::ContractLanguage::TSX
				| Eliminate::Contract::Language::ContractLanguage::JS
				| Eliminate::Contract::Language::ContractLanguage::JSX
		)
	) {
		true => {
			Eliminate::Stage::TypeScript::Checked::Fn(
				&Source,

				&FilePath.display().to_string(),

				&Rules,

				::Generator::TypeCheck::Counts,
			)
			.map_err(super::Refused::Fn)?
		},

		false => {
			Eliminate::Transform::Apply::Preserve::Counted::Fn(&Source, &Rules)
				.map_err(|Cause| {
					match Cause {
						Eliminate::Contract::Error::ContractErrorEnum::Parse {
							Source,
							..
						} => {
							Eliminate::Contract::Error::ContractErrorEnum::Parse {
								Path:FilePath.display().to_string(),

								Source,
							}
						},

						Other => Other,
					}
				})
				.map_err(super::Refused::Fn)?
		},
	};

	let Rewritten = M!(Let_Some(Transformed, Rewritten, {
		return Ok((crate::Stats::CLIEliminateStatsRow::default(), None));
	}));

	let Rewritten = match Options.Reformat {
		true => {
			M!(Take_Some_Or(
				crate::Format::Fn(&Rewritten),

				Formatted,

				Rewritten
			))
		},

		false => Rewritten,
	};

	let Contribution = crate::Stats::CLIEliminateStatsRow {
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
			Hosted::File::WriteChanged::Fn(FilePath, &Rewritten)
				.map_err(std::io::Error::other)?;

			let _ = Hosted::Scan::Cache::Invalidate_Any(FilePath);
		},
	}

	Ok((Contribution, None))
}

use std::path::Path;
