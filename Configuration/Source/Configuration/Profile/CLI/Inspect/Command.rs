//! # Configuration::Profile::CLI::Inspect::Command: The build command a profile kind runs.
//!
//! ## Contract
//!
//! - `Fn`: The build command a profile kind runs.
//!
//! ## Limits
//!
//! - One leaf of `Configuration::Profile::CLI::Inspect`; the parent module owns
//!   the shared contract.

/// The build command a profile kind runs.
pub fn Fn(Name:&str, Config:&Configuration::Struct) -> String {

	// Determine the command from the profile kind.
	let CommandKey = if Name.starts_with("production")

		|| Name.starts_with("release")

		|| Name.starts_with("web")

	{
		"production"
	} else {
		Name.split('-').next().unwrap_or("debug")
	};

	let Fallback = |_Key:&str| -> String {
		match Name.starts_with("web") {
			// The browser profile has no Tauri build: its product is the
			// server tree `Rest server` produces.
			true => "Rest server".to_string(),

			false => {
				match Name.starts_with("production") {
					true => "pnpm tauri build".to_string(),

					false => "pnpm tauri build --debug".to_string(),
				}
			},
		}
	};

	match &Config.BuildCommands {
		Some(BuildCommands) => {
			BuildCommands
				.get(CommandKey)
				.cloned()
				.unwrap_or_else(|| Fallback(CommandKey))
		},

		None => Fallback(CommandKey),
	}
}

use crate::{
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::Error::{Enum, Result::Type},
};
