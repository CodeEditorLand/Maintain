//=============================================================================//
// File Path: Element/Maintain/Source/Function/Format.rs
//=============================================================================//
// Module: Format
//
// Brief Description: The formatting pass, one question per file.
//
// WHY THIS EXISTS:
// ================
//
// Formatting the tree is four questions that must not be answered twice:
// which files exist (the walk), which pass owns one (the extension), what
// the pass does (one module per pass), and what the run reports (one
// renderer). Keeping them apart means `--only` selects from a finished
// list instead of re-walking the tree, and it means the two passes written
// in Rust and the four programs the tree already trusts reach the files
// through the same targets.
//
// WHAT IT REFUSES:
// ================
//
// - A second spawn site: every program below reaches the process seam in
//   `Function::Command`, so one file in this crate starts a process and the
//   rest call it.
// - A per-file call: each program receives a batch, because a spawn per
//   file over this tree is the difference between seconds and minutes.
// - A formatter written here: the two passes that are Rust are the ones
//   whose behaviour is a rule (`LineEnding`, `Markdown`); the four that
//   belong to a program stay a program, and each module says so.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// Which pass owns one file, from its extension.
pub mod Dispatch;

/// Normalise the line endings and the final newline of a text file.
pub mod LineEnding;

/// Normalise the tables of a Markdown file.
pub mod Markdown;

/// Format Python with `ruff format`.
pub mod Python;

/// Run the passes the tree asked for, or print what they would cover.
pub mod Run;

/// Format Rust with `rustfmt`.
pub mod Rust;

/// Format shell scripts with `shfmt`.
pub mod Shell;

/// Render a run as the lines the verb prints.
pub mod Show;

/// The files of one tree, each paired with the pass that owns it.
pub mod Tree;

/// Format every file Prettier owns.
pub mod TypeScript;
