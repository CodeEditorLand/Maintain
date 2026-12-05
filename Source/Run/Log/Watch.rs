//! # Run::Log::Watch: the watch-mode status line
//!
//! ## What this is
//!
//! The one line that states whether watch mode is on.
//!
//! ## What it refuses
//!
//! - A rewritten text: the two sentences are the contract.

/// Log the watch-mode status of one run.
pub fn Fn(Enabled:bool) {
	use colored::Colorize;
	use log::info;

	match Enabled {
		true => {
			info!("Watch mode {}", "enabled".green());
		},

		false => {
			info!("Watch mode disabled");
		},
	}
}
