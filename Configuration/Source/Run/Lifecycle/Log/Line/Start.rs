//! # Run::Lifecycle::Log::Line::Start: the start line
//!
//! ## Contract
//!
//! - `Fn(Command:&str)`: print one `Report::Line` note `Starting run:
//!   <Command>`.
//! - `MUST` emit the label `Starting run: ` before `<Command>` verbatim.
//! - Refuses a rewritten label: the single `format!` literal is the only text.
//!
//! ## Limits
//!
//! - Does not quote, escape or split `Command`; it prints the string as given.
//! - Does not start the command; the caller owns the process.

/// Print the start line of one run command.
pub fn Fn(Command:&str) {

	Report::Line(Word::Note, &[&format!("Starting run: {}", Command)]);
}

use Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::Report;
