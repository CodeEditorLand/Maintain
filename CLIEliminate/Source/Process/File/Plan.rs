//! # CLIEliminate::Process::File::Plan: one file read, transformed and formatted, never written
//!
//! ## Contract
//!
//! - `Fn(FilePath:&Path, Options:&CLIEliminateCLIEliminate, Denied:&[String]) -> Result::Type<FilePlan>`:
//!   read one file, run the byte-preserving script inliner with the denied
//!   promoted export names (`Stage::TypeScript::Plan::Fn` and
//!   `Generator::TypeCheck::Counts`) or the Rust inliner
//!   (`Transform::Apply::Preserve::Counted::Fn`), format the result when
//!   `Options.Reformat` is true, and return the original text, final text,
//!   normalized workspace key and per-file stats without writing.
//! - `MUST` stamp the file path onto a parse error (mechanism: `Refused::Fn`).
//! - `MUST NOT` print or write anything (mechanism: pure in-memory plan).
//!
//! ## Limits
//!
//! - A missing formatter or a failed format keeps the inlined text.
//! - Returns default stats and the original text when the transform made no
//!   change.

/// One file's in-memory plan: original text, final text and per-file stats.
pub(in crate::Process) struct FilePlan {
	/// The file the plan read.
	pub FilePath: std::path::PathBuf,

	/// Normalized absolute workspace key of the file.
	pub Key: String,

	/// The text read from disk.
	pub Original: String,

	/// The text to write after transform, formatting and denial.
	pub Text: String,

	/// This file's transform stats (FilesModified 1 when the transform changed it).
	pub Stats: crate::Stats::CLIEliminateStatsRow,
}

/// Plan one file's read, transform and format without writing it.
///
/// # Errors
///
/// Returns `Err` when the file cannot be read or the inliner fails.
pub(in crate::Process) fn Fn(
	FilePath: &std::path::Path,

	Options: &crate::CLIEliminateCLIEliminate,

	Denied: &[String],
) -> ::Generator::Runtime::Error::Result::ErrorResultType<FilePlan> {
	let mut Rules = Eliminate::Contract::Options::New::Of(Options.MaxSize);

	Rules.Body.InlineComments = Options.InlineComments;

	let Source = Hosted::Scan::File::Text(FilePath)?;

	let Original = (&*Source).to_string();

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
			Eliminate::Stage::TypeScript::Plan::Fn(
				&Source,
				&FilePath.display().to_string(),
				&Rules,
				Denied,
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
								Path: FilePath.display().to_string(),

								Source,
							}
						},

						Other => Other,
					}
				})
				.map_err(super::Refused::Fn)?
		},
	};

	let (Text, Stats) = match Transformed {
		Some(Rewritten) => {
			let Formatted = match Options.Reformat {
				true => crate::Format::Fn(&Rewritten).unwrap_or(Rewritten),

				false => Rewritten,
			};

			(
				Formatted,

				crate::Stats::CLIEliminateStatsRow {
					BindingsInlined: Inlined,

					FilesModified: 1,

					FilesProcessed: 0,
				},
			)
		},

		None => (
			Original.clone(),

			crate::Stats::CLIEliminateStatsRow::default(),
		),
	};

	Ok(FilePlan {
		FilePath: FilePath.to_path_buf(),

		Key: super::super::Workspace::Path::Encode(FilePath),

		Original,

		Text,

		Stats,
	})
}