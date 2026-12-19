//! # Format: the formatting pass and the values it decides
//!
//! ## What this is
//!
//! The format context: the six passes the `Format` command can run, the
//! pair the walk produces, the record of one pass over one file, the run
//! that reads the tree and the renderer that prints it.
//!
//! ## Why it exists
//!
//! Formatting the tree is four questions that must not be answered twice:
//! which files exist (the walk), which pass owns one (the extension), what
//! the pass does (one module per pass), and what the run reports (one
//! renderer). Keeping them apart means `--Only` selects from a finished
//! list instead of re-walking the tree, and it means the passes written in
//! Rust and the four programs the tree already trusts reach the files
//! through the same targets.
//!
//! ## What it refuses
//!
//! - A second spawn site: every program below reaches the process seam in
//!   `Runtime::Command`, so one subtree in this crate starts a process.
//! - A per-file call: each program receives a batch, because a spawn per file
//!   over this tree is the difference between seconds and minutes.
//! - A formatter written here: the passes that are Rust are the ones whose
//!   behaviour is a rule (`LineEnding`, `Markdown`, `Blank`); the four that
//!   belong to a program stay a program, and each module says so.
//!
//! Schema index: `Format` declares the format context of the crate.

pub mod Blank;

pub mod Dispatch;

pub mod Generated;

pub mod Keys;

pub mod Kind;

pub mod LineEnding;

pub mod Markdown;

pub mod Outcome;

pub mod Python;

pub mod Report;

pub mod Run;

pub mod Rust;

pub mod Shell;

pub mod Show;

pub mod Target;

pub mod Tree;

pub mod TypeScript;
