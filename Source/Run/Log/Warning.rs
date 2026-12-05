
//! # Run::Log::Warning: the warning line
//!
//! ## What this is
//!
//! One yellow line at warning level, used by a caller that wants the colour
//! and the level without a second format.
//!
//! ## What it refuses
//!
//! - A plain line: the colour is the contract.

/// Log one warning message.
pub fn Fn(Message:&str) {
	use colored::Colorize;
	use log::warn;

	warn!("{}", Message.yellow());
}
