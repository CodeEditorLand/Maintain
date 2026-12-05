
//! # Run::Log::Success: the success line
//!
//! ## What this is
//!
//! One green line at info level, used by a caller that wants the colour and
//! the level without a second format.
//!
//! ## What it refuses
//!
//! - A plain line: the colour is the contract.

/// Log one success message.
pub fn Fn(Message:&str) {
	use colored::Colorize;
	use log::info;

	info!("{}", Message.green());
}
