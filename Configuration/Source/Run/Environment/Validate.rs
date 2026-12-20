//! # Run::Environment::Validate: the environment validator
//!
//! ## Contract
//!
//! - `Fn(Environment:&HashMap<String, String>) -> Vec<String>`: return a
//!   message for a missing `NODE_VERSION`, a missing `NODE_ENV`, no workbench
//!   from `Workbench::Names` set to `"true"`, and a present `LIVE_RELOAD_PORT`
//!   that is not a non-zero `u16`.
//! - `MUST` return every message instead of printing it.
//!
//! ## Limits
//!
//! - Accepts an absent `LIVE_RELOAD_PORT`; only a present value is parsed.
//! - Does not validate values beyond presence, workbench flags and the port.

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

	let Workbenches = super::Workbench::Names;

	let HasWorkbench = Workbenches.iter().any(|Name| {
		Environment.get(*Name).map(|Value| Value == "true").unwrap_or(false)
	});

	match HasWorkbench {
		true => {},

		false => {
			Errors.push(format!(
				"At least one workbench must be enabled ({})",

				Workbenches.join(", ")
			));
		},
	}

	match M!(Environment |> Key("LIVE_RELOAD_PORT")) {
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
