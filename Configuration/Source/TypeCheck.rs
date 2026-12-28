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
//!   type-check gate for generated TypeScript, re-exported from
//!   `Syntactic::TypeScript::Validate`.
//! - `MUST` reuse the one tsrs session in `Syntactic::TypeScript::Validate`,
//!   never open a second compiler system or sink (mechanism: `pub use`
//!   re-exports below and `Syntactic::TypeScript::Validate::Gate::Fn` for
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
pub fn Is_Script(Path:&Path) -> bool {

	matches!(
		Eliminate::Contract::Language::Of::Fn(Path),

		Some(
			Eliminate::Contract::Language::Enum::TS
				| Eliminate::Contract::Language::Enum::TSX
				| Eliminate::Contract::Language::Enum::JS
				| Eliminate::Contract::Language::Enum::JSX
		)
	)
}

use std::path::Path;

pub use Syntactic::TypeScript::Validate::{

	Counts::Fn as Counts,

	Diagnostic::Struct as Diagnostic,

	Fn::Fn,

	Gate::Fn as Gate,

	Report::Struct as Report,

	Text::Fn as Text,
};
