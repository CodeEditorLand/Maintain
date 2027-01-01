//! # Run::Lifecycle::Process::Shutdown: the shutdown path
//!
//! ## Contract
//!
//! - `Fn()`: print one `Report::Line` note `Shutting down run process...`.
//! - `MUST` emit that exact sentence through `Report::Line` with `Word::Note`.
//! - Refuses a rewritten text: the single string literal is the only text.
//!
//! ## Limits
//!
//! - Does not signal, kill or wait for a child process; it prints the line
//!   only.

/// Print the shutdown line for a development run.
pub fn Fn() { Report::Line(Word::Note, &["Shutting down run process..."]); }

use Evidential::Record::Word::Enum::RecordWord as Word;

use ::Runtime::Report;
