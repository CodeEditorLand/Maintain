
//! # Build::Rhai::Register: the functions a script may call
//!
//! ## What this is
//!
//! Registers the seven helpers a build script may call: the operating
//! system, architecture and family names, a read-only environment read, a
//! path existence check, a UNIX timestamp, and a line printer.
//!
//! ## Why it exists
//!
//! A script computes environment variables, so it needs to read the
//! machine it is configuring for. Keeping the list in one function means a
//! script cannot call a helper that one entry point registered and another
//! did not.
//!
//! ## What it refuses
//!
//! - A write: the environment read is read-only by construction.
//! - A renamed helper: the script-facing names are the contract.
//! - A panicking timestamp: a clock before the epoch reads as zero.

use rhai::Engine;

/// Register the helper functions a build script may call.
pub fn Fn(Engine:&mut Engine) {
	// System information.
	Engine.register_fn("get_os_type", || std::env::consts::OS.to_string());

	Engine.register_fn("get_arch", || std::env::consts::ARCH.to_string());

	Engine.register_fn("get_family", || std::env::consts::FAMILY.to_string());

	// Read-only environment access.
	Engine.register_fn("get_env", |Name:&str| -> String {
		std::env::var(Name).unwrap_or_default()
	});

	// File-system utilities.
	Engine.register_fn("path_exists", |Path:&str| -> bool {
		std::path::Path::new(Path).exists()
	});

	// Time utilities.
	Engine.register_fn("timestamp", || -> i64 {
		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.unwrap_or_default()
			.as_secs() as i64
	});

	// Logging.
	Engine.register_fn("print", |Text:&str| {
		println!("[Rhai] {}", Text);
	});
}
