//! # Run::Log::HotReload: the hot-reload status line
//!
//! ## What this is
//!
//! The one line that states whether hot reload is on, and the port it is on
//! when it is.
//!
//! ## What it refuses
//!
//! - A rewritten text: the two sentences are the contract.

/// Log the hot-reload status of one run.
pub fn Fn(Enabled:bool, Port:u16) {
	use colored::Colorize;
	use log::info;

	match Enabled {
		true => {
			info!("Hot-reload enabled on port {}", Port.to_string().cyan());
		},

		false => {
			info!("Hot-reload disabled");
		},
	}
}
