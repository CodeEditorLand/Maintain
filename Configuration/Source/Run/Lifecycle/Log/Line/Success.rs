//! # Run::Lifecycle::Log::Line::Success: the success line
//!
//! ## Contract
//!
//! - `Fn(Message:&str)`: print one `Report::Line` `Word::Pass` record with
//!   `Message` colored green.
//! - `MUST` color the message green and use the `Pass` record word.
//! - Refuses a plain line: `Message.green()` is applied unconditionally.
//!
//! ## Limits
//!
//! - Does not add a prefix or choose another record word; both are fixed here.
//! - Does not format `Message`; it is printed as given inside the colour.

/// Print one success message in green.
pub fn Fn(Message:&str) {

	Report::Line(Word::Pass, &[&format!("{}", Message.green())]);
}

use colored::Colorize;

use Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::Report;
