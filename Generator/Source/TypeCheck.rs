//! # TypeCheck: type-check TypeScript with the tsrs compiler library
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Fast>, <SkipLibCheck>) -> Result<Report, String>`:
//!   type-checks a script file or a project directory in-process through the
//!   vendored `tsrs` crates.
//! - `Text(<Source>, <Path>, <Fast>, <SkipLibCheck>) -> Result<Report,
//!   String>`: type-checks `Source` as if it were the file at `Path`,
//!   overlaying the text in memory through `wrapvfs` with no disk write.
//! - `Is_Script(<Path>) -> bool`: whether the path has one of the eight script
//!   extensions (`ts`, `tsx`, `mts`, `cts`, `js`, `jsx`, `mjs`, `cjs`).
//! - `Counts(<Source>, <Path>) -> Option<BBTreeMap<String, usize>>`: error
//!   codes and their counts, or `None` when the checker cannot run; the
//!   validator `Eliminate` and `Codegen::Output::Eliminated` hand to the
//!   `Eliminate` library.
//! - `Gate(<Label>, <Source>, <Path>) -> Result<(), String>`: the shared tsrs
//!   type-check gate for generated TypeScript, delegated to
//!   `Syntactic::TypeScript::Validate::Gate::Fn`.
//! - `Report` and `Diagnostic`: the shared report and diagnostic shapes,
//!   aliased from `Syntactic::TypeScript::Validate`.
//! - `MUST` reuse the one tsrs session in `Syntactic::TypeScript::Validate`,
//!   never open a second compiler system or sink (mechanism: the forwarding
//!   functions below and `Syntactic::TypeScript::Validate::Gate::Fn` for
//!   generated TypeScript).
//! - Refuses a directory without `tsconfig.json`: `Fn` returns `Err`
//!   (mechanism: `Result`).
//! - Refuses a process per run: the compiler runs in-process over the shared
//!   `Capture`, which buffers writes and reports a non-TTY output.
//!
//! ## Limits
//!
//! - Does not write files: both entry points pass `--noEmit`, and `Text`
//!   overlays the source in memory.
//! - Does not spawn a `tsrs` process; the shared session delegates only to the
//!   compiler's own `spawn_process` for child programs.
//! - `Text` leaks its wrapped filesystem with `Box::leak` for the process
//!   lifetime.
//! - Does not print the compiler's output; it returns it in `Report::Output`.
//!
//! Because: Maintain's `TypeCheck` verb, `Eliminate`'s count guard and the
//! `tsrs` generation gate all read one compiler session, one overlay and one
//! structured diagnostic sink.

/// Whether a path names a script the checker reads.
pub fn Is_Script(Path: &Path) -> bool {

	matches!(
		Eliminate::Contract::Language::Of::Fn(Path),

		Some(
			Eliminate::Contract::Language::ContractLanguage::TS
				| Eliminate::Contract::Language::ContractLanguage::TSX
				| Eliminate::Contract::Language::ContractLanguage::JS
				| Eliminate::Contract::Language::ContractLanguage::JSX
		)
	)
}

/// Type-check a script file or a project directory in-process.
///
/// # Errors
///
/// Returns `Err` when the current directory cannot be read, or when `Path` is
/// a directory without `tsconfig.json`.
pub fn Fn(
	Path: &Path,

	Fast: bool,

	SkipLibCheck: bool,
) -> Result<Report, String> {

	Syntactic::TypeScript::Validate::Fn::Fn(Path, Fast, SkipLibCheck)
}

/// Type-check a script text as if it were the file at `Path`, in memory.
///
/// # Errors
///
/// Returns `Err` when the current directory cannot be read.
pub fn Text(
	Source: &str,

	Path: &Path,

	Fast: bool,

	SkipLibCheck: bool,
) -> Result<Report, String> {

	Syntactic::TypeScript::Validate::Text::Fn(Source, Path, Fast, SkipLibCheck)
}

/// Error codes and their counts for one script text, or `None` when the
/// checker cannot run.
pub fn Counts(
	Source: &str,

	Path: &Path,
) -> Option<bbtree::unsync::BBTreeMap<String, usize>> {

	Syntactic::TypeScript::Validate::Counts::Fn(Source, Path)
}

/// Type-check one generated script and refuse every tsrs error with structured
/// diagnostics filtered to the generated file.
///
/// # Errors
///
/// Returns `Err` with the label and every structured error diagnostic for the
/// generated file when the compiler reports an error or a non-success status,
/// and when the checker cannot run.
pub fn Gate(Label: &str, Source: &str, Path: &Path) -> Result<(), String> {

	Syntactic::TypeScript::Validate::Gate::Fn(Label, Source, Path)
}

/// What one check reported.
pub type Report = Syntactic::TypeScript::Validate::Report::ValidateReportRow;

/// One diagnostic reported by `tsrs`.
pub type Diagnostic =
	Syntactic::TypeScript::Validate::Diagnostic::ValidateDiagnosticRow;

use std::path::Path;
