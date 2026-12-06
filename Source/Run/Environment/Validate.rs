//! # Run::Environment::Validate: the environment validator
//!
//! ## What this is
//!
//! The checks a resolved environment must pass before a server starts: a
//! Node.js version, a Node.js environment, at least one workbench, and a
//! usable live-reload port.
//!
//! ## Why it exists
//!
//! A missing workbench produces a server that starts and renders nothing, so
//! the check belongs before the child process rather than after it. The
//! messages are returned, not printed, so the caller owns the output.
//!
//! ## What it refuses
//!
//! - A printed message: the caller decides where it goes.
//! - A silent pass: every failure is a returned sentence.

use std::collections::HashMap;

/// Validate a resolved environment, returning every problem it found.
pub fn Fn(Environment:&HashMap<String, String>) -> Vec<String> {
	let mut Errors = Vec::new();

	match Environment.contains_key("NODE_VERSION") {
		true => {},

		false => {
			Errors.push(
				"NODE_VERSION environment variable is required".to_string(),
			);
		},
	}

	match Environment.contains_key("NODE_ENV") {
		true => {},

		false => {
			Errors
				.push("NODE_ENV environment variable is required".to_string());
		},
	}

	let Workbenches = ["Browser", "Wind", "Mountain", "Electron"];

	let HasWorkbench = Workbenches.iter().any(|Name| {
		Environment.get(*Name).map(|Value| Value == "true").unwrap_or(false)
	});

	match HasWorkbench {
		true => {},

		false => {
			Errors.push(
				concat!(
					"At least one workbench must be enabled (Browser, ",
					"Wind, Mountain, or Electron)"
				)
				.to_string(),
			);
		},
	}

	match Environment.get("LIVE_RELOAD_PORT") {
		Some(PortText) => {
			match PortText.parse::<u16>() {
				Ok(Port) => {
					match Port == 0 {
						true => {
							Errors.push(
								"LIVE_RELOAD_PORT cannot be 0".to_string(),
							);
						},

						false => {},
					}
				},

				Err(_Cause) => {
					Errors.push(
						"LIVE_RELOAD_PORT must be a valid port number"
							.to_string(),
					);
				},
			}
		},

		None => {},
	}

	Errors
}
