
//! # Run::Log::Failure: the error line
//!
//! ## What this is
//!
//! One red line at error level, used by a caller that wants the colour and
//! the level without a second format.
//!
//! ## What it refuses
//!
//! - A plain line: the colour is the contract.

/// Log one error message.
pub fn Fn(Message:&str) {
	use colored::Colorize;
	use log::error;

	error!("{}", Message.red());
}
